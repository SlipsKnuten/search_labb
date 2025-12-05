use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::task::JoinSet;

pub struct AsyncSearch {
    search_term: Arc<String>,
    result: Arc<Mutex<Vec<String>>>,
}

impl AsyncSearch {
    pub fn new(search_term: &str) -> Self {
        Self {
            search_term: Arc::new(search_term.to_string()),
            result: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub async fn search(self: Arc<Self>, path: &str) {
        let mut join_set: JoinSet<Vec<PathBuf>> = JoinSet::new();

        join_set.spawn(Arc::clone(&self).process_directory(PathBuf::from(path)));

        while let Some(result) = join_set.join_next().await {
            if let Ok(subdirs) = result {
                for subdir in subdirs {
                    join_set.spawn(Arc::clone(&self).process_directory(subdir));
                }
            }
        }
    }

    pub async fn get_result(&self) -> Vec<String> {
        self.result.lock().await.clone()
    }

    async fn process_directory(self: Arc<Self>, path: PathBuf) -> Vec<PathBuf> {
        let mut subdirs = Vec::new();

        let Ok(mut entries) = tokio::fs::read_dir(&path).await else {
            return subdirs;
        };

        while let Ok(Some(entry)) = entries.next_entry().await {
            let Ok(file_type) = entry.file_type().await else {
                continue;
            };

            if file_type.is_dir() {
                subdirs.push(entry.path());
            } else if file_type.is_file() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.contains(self.search_term.as_str()) {
                        let mut result = self.result.lock().await;
                        result.push(entry.path().to_string_lossy().to_string());
                    }
                }
            }
        }

        subdirs
    }
}
