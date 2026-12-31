// Copyright 2026 opendal-contrib authors
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use opendal_core::EntryMode;
use opendal_core::ErrorKind;
use opendal_core::Operator;
use opendal_core::Result;
use opendal_service_cacache::Cacache;

const DATADIR_ENV: &str = "OPENDAL_CACACHE_DATADIR";

struct TestDir {
    path: PathBuf,
}

impl TestDir {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);

        let base = match std::env::var_os(DATADIR_ENV) {
            Some(value) if !value.is_empty() => PathBuf::from(value),
            _ => std::env::temp_dir(),
        };
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock must be after the Unix epoch")
            .as_nanos();
        let path = base.join(format!(
            "opendal-cacache-test-{}-{}-{}",
            std::process::id(),
            nonce,
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("create temporary directory");

        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).expect("read directory") {
        let path = entry.expect("read directory entry").path();
        if path.is_dir() {
            files.extend(files_under(&path));
        } else if path.is_file() {
            files.push(path);
        }
    }
    files
}

#[tokio::test]
async fn configured_datadir_store_persists_data() -> Result<()> {
    tokio::time::timeout(Duration::from_secs(10), async {
        let dir = TestDir::new();
        let datadir = dir.path().to_str().expect("valid utf-8 path");
        let content: &[u8] = b"opendal cacache datadir";

        let op = Operator::new(Cacache::default().datadir(datadir))?;

        let written = op.write("nested/data.bin", content.to_vec()).await?;
        assert_eq!(written.content_length(), content.len() as u64);

        let stat = op.stat("nested/data.bin").await?;
        assert_eq!(stat.mode(), EntryMode::FILE);
        assert_eq!(stat.content_length(), content.len() as u64);

        let read = op.read("nested/data.bin").await?;
        assert_eq!(read.to_bytes().as_ref(), content);

        let content_files = files_under(&dir.path().join("content-v2"));
        assert!(
            content_files
                .iter()
                .any(|path| fs::read(path).expect("read persisted content").as_slice() == content),
            "written data must be persisted under content-v2"
        );
        assert!(
            !files_under(&dir.path().join("index-v5")).is_empty(),
            "cacache index must be persisted under index-v5"
        );

        let reopened = Operator::new(Cacache::default().datadir(datadir))?;
        let persisted = reopened.read("nested/data.bin").await?;
        assert_eq!(persisted.to_bytes().as_ref(), content);

        reopened.delete("nested/data.bin").await?;
        let err = reopened.read("nested/data.bin").await.unwrap_err();
        assert_eq!(err.kind(), ErrorKind::NotFound);

        let after_delete = Operator::new(Cacache::default().datadir(datadir))?;
        let err = after_delete.read("nested/data.bin").await.unwrap_err();
        assert_eq!(err.kind(), ErrorKind::NotFound);

        Ok::<_, opendal_core::Error>(())
    })
    .await
    .expect("test timed out")
}
