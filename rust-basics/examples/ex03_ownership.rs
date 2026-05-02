// run: cargo run --example ex03_ownership

fn main() {
    let s = String::from("just testing"); // s là một String, có ownership của chuỗi "just testing"

    takes_ownership(s); // move ownership vào hàm, sau đó s không còn hợp lệ
    // println!("{}", s); // lỗi vì s đã bị move
    
    // borrow_example(&s);
    // println!("{}", s); // vẫn dùng được vì chỉ borrow
}

fn borrow_example(s: &String) {
    println!("{}", s); // borrow, không move
}

fn takes_ownership(s: String) {
    println!("{}", s);
}

// Dùng take_ownership để lấy ownership của s, sau đó s không còn hợp lệ
// Dùng borrow_example để chỉ mượn s, sau đó s vẫn hợp lệ, mượn bằng dấu & để chỉ mượn, không move
