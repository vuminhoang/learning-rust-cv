// run: cargo run --example ex05_enum_match
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

fn process(msg: Message) {
    match msg {
        Message::Quit => println!("Quit"),
        Message::Move { x, y } => println!("Move to ({}, {})", x, y),
        Message::Write(s) => println!("Write: {}", s),
    }
}

fn main() {
    let msg1 = Message::Quit;
    let msg2 = Message::Move { x: 10, y: 20 };
    let msg3 = Message::Write(String::from("Hello Rust"));

    process(msg1);
    process(msg2);
    process(msg3);
}

// enum: định nghĩa một kiểu dữ liệu có nhiều biến thể (variant), mỗi variant có thể chứa dữ liệu khác nhau
// - Quit: không chứa gì
// - Move { x, y }: chứa struct với 2 field
// - Write(String): chứa 1 giá trị String
//
// match: so khớp giá trị enum, bắt buộc phải xử lý TẤT CẢ variant (exhaustive)
// Nếu thiếu 1 variant thì compiler báo lỗi → tránh quên xử lý case
//
// So sánh enum vs struct+impl:
// - struct+impl: 1 kiểu dữ liệu cố định, có nhiều method → "1 thứ làm được nhiều việc"
//   VD: struct Animal { name, speed } + impl Animal { fn run(), fn eat() }
// - enum+match: nhiều biến thể khác nhau, xử lý theo từng biến thể → "nhiều thứ, mỗi thứ xử lý khác nhau"
//   VD: enum Animal { Dog(String), Cat(String) } + match để xử lý riêng Dog/Cat
