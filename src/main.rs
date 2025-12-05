use std::sync::Arc;
use std::time::Instant;

mod async_search;
mod multi_threaded_search;
mod single_thread_search;

#[tokio::main]
async fn main() {
    let search_term = "";
    let search_path = r"C:\Users\gurra\Downloads";

    // Single-threaded recursive search
    let single = single_thread_search::SingleThreadSearch::new(search_term);
    let start = Instant::now();
    single.search(std::path::Path::new(search_path)).unwrap();
    let duration = start.elapsed();
    println!("Single-threaded: Found {} files in {:?}", single.get_result().len(), duration);

    // Multi-threaded search
    let multi = Arc::new(multi_threaded_search::MultiThreadSearch::new(search_term));
    let start = Instant::now();
    multi.clone().search(std::path::Path::new(search_path), 100);
    let duration = start.elapsed();
    println!("Multi-threaded: Found {} files in {:?}", multi.get_result().len(), duration);

    // Async search
    let async_searcher = Arc::new(async_search::AsyncSearch::new(search_term));
    let start = Instant::now();
    async_searcher.clone().search(search_path).await;
    let duration = start.elapsed();
    println!("Async: Found {} files in {:?}", async_searcher.get_result().await.len(), duration);
}
