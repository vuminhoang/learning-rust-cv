// run: cargo run --example ex06_thread_channel
use std::thread;
use std::sync::mpsc;

fn main() {
    // Tạo channel để trao đổi dữ liệu giữa các thread.
    // tx là đầu gửi, rx là đầu nhận.
    // mpsc là viết tắt của "multiple producer, single consumer", nghĩa là có thể có nhiều thread gửi dữ liệu vào channel, nhưng chỉ có một thread nhận dữ liệu từ channel.
    let (tx, rx) = mpsc::channel();

    // Tạo một thread mới.
    // `move` dùng để chuyển quyền sở hữu của tx vào thread con,
    // để thread này có thể dùng tx mà không phụ thuộc vào main nữa.
    thread::spawn(move || {
        // Gửi chuỗi "Hello" từ thread con qua channel.
        // Nếu bên nhận đã bị đóng thì chương trình sẽ báo lỗi ở unwrap().
        tx.send("Hello").unwrap();
    });

    // Thread chính đứng chờ cho tới khi nhận được dữ liệu từ channel.
    // Khi nhận được thì in kết quả ra màn hình.
    println!("Got: {}", rx.recv().unwrap());
}
