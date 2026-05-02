// run: cargo run --example ex02_mutable
fn main() {
    let a = 1;
    let mut b = 2; // b là một biến mutable, có thể thay đổi giá trị sau khi đã gán
    // a = 3; // lỗi vì a là một biến immutable, không thể thay đổi giá trị sau khi đã gán
    b = 4; // hợp lệ vì b là một biến mutable, có thể thay đổi giá trị sau khi đã gán

    // tương tự với biến string
    let s1 = String::from("hello"); // s1 là một biến immutable, có ownership của chuỗi "hello"
    let mut s2 = String::from("world"); // s2 là một biến mutable
    // s1.push_str(" guys"); // lỗi vì s1 là một biến immutable, không thể thay đổi giá trị sau khi đã gán
    s2.push_str(" guys"); // hợp lệ vì s2 là một biến mutable, có thể thay đổi giá trị sau khi đã gán

    println!("a: {}, b: {}, s1: {}, s2: {}", a, b, s1, s2);
}

// mutable không làm cho kiểu dữ liệu khác đi, nó chỉ là đánh dấu cho phép thay đổi giá trị của biến sau khi đã gán, còn immutable thì không cho phép thay đổi giá trị của biến sau khi đã gán
