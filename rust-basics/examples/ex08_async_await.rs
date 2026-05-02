// run: cargo run --example ex08_async_await

use tokio::time::{sleep, Duration, Instant};

async fn fetch_user() -> String {
    sleep(Duration::from_secs(1)).await; // giả lập gọi API mất 1 giây
    "User: Minh".to_string()
}

async fn fetch_email() -> String {
    sleep(Duration::from_secs(2)).await; // giả lập gọi API mất 2 giây
    "Email: minh@example.com".to_string()
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    println!("--- Chạy tuần tự ---");
    let user = fetch_user().await;
    let email = fetch_email().await;
    println!("{}, {}", user, email);
    println!("Thời gian: {:.2?}\n", start.elapsed());

    let start = Instant::now();
    println!("--- Chạy song song với join! ---");
    let (user, email) = tokio::join!(fetch_user(), fetch_email());
    println!("{}, {}", user, email);
    println!("Thời gian: {:.2?}", start.elapsed());
}

// xem thêm giải thích tại ex08_async_await.md
