use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub struct MultiThreadSearch {
    search_term: Arc<String>,
    result: Arc<Mutex<Vec<String>>>,
    active_workers: Arc<AtomicUsize>,
    work_queue: Arc<Mutex<VecDeque<PathBuf>>>,
}

impl MultiThreadSearch {
    pub fn new(search_term: &str) -> Self {
        Self {
            search_term: Arc::new(search_term.to_string()),
            result: Arc::new(Mutex::new(Vec::new())),
            active_workers: Arc::new(AtomicUsize::new(0)),
            work_queue: Arc::new(Mutex::new(VecDeque::new())),
        }
    }

    fn worker(self: Arc<Self>) {
        loop {
            let path = {
                let mut queue = self.work_queue.lock().unwrap();
                queue.pop_front()
            };

            match path {
                Some(p) => {
                    self.active_workers.fetch_add(1, Ordering::SeqCst);
                    self.process_directory(&p);
                    self.active_workers.fetch_sub(1, Ordering::SeqCst);
                }
                None => {
                    if self.active_workers.load(Ordering::SeqCst) == 0 {
                        break;
                    }
                    thread::sleep(Duration::from_micros(100));
                }
            }
        }
    }

    fn process_directory(&self, path: &PathBuf) {
        let entries = match std::fs::read_dir(path) {
            Ok(e) => e,
            Err(_) => return,
        };

        for entry in entries {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };

            let file_type = match entry.file_type() {
                Ok(ft) => ft,
                Err(_) => continue,
            };

            if file_type.is_dir() {
                self.work_queue.lock().unwrap().push_back(entry.path());
            } else if file_type.is_file() {
                let filename = entry.file_name().to_string_lossy().to_string();
                if filename.contains(self.search_term.as_str()) {
                    self.result.lock().unwrap().push(entry.path().to_string_lossy().to_string());
                }
            }
        }
    }

    pub fn search(self: Arc<Self>, start_path: &std::path::Path, cpu_percent: u8) {
        let num_threads = (num_cpus::get() * cpu_percent as usize / 100).max(1);

        self.work_queue.lock().unwrap().push_back(start_path.to_path_buf());

        let mut handles: Vec<JoinHandle<()>> = Vec::new();

        for _ in 0..num_threads {
            let search_clone = Arc::clone(&self);
            let handle = thread::spawn(move || {
                search_clone.worker();
            });
            handles.push(handle);
        }

        for handle in handles {
            handle.join().unwrap();
        }
    }

    pub fn get_result(&self) -> Vec<String> {
        self.result.lock().unwrap().clone()
    }
}
