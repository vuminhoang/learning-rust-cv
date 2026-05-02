// run: cargo run --example ex07_thread_channel_p2
use std::thread;
use std::sync::mpsc;

fn main() {
    // Tạo channel chung để các thread gửi dữ liệu về main
    let (tx, rx) = mpsc::channel();

    // Vì mỗi thread sẽ lấy ownership của sender khi dùng `move`,
    // nên cần clone tx ra thành nhiều sender khác nhau
    let tx1 = tx.clone();
    let tx2 = tx.clone();

    // Thread con thứ nhất gửi một message về channel
    thread::spawn(move || {
        tx1.send("Hello from thread 1").unwrap();
    });

    // Thread con thứ hai cũng gửi một message về cùng channel
    thread::spawn(move || {
        tx2.send("Hello from thread 2").unwrap();
    });

    // Thread chính nhận lần lượt 2 message từ channel
    // Thứ tự nhận có thể khác nhau tùy thread nào chạy trước
    // recv() sẽ block cho đến khi có message được gửi đến, dữ liệu trong tx đã bị drop sau khi gửi, nên nếu gọi recv() thêm lần nữa sẽ bị lỗi, vì không còn sender nào nữa
    // println!("{}", rx.recv().unwrap());
    // println!("{}", rx.recv().unwrap());

    drop(tx); // drop tx để dùng vòng lặp an toàn hơn, nếu không loop sẽ lỗi

    // Giờ có thể dùng vòng lặp an toàn
    for msg in rx {
        println!("{}", msg);
}
}
