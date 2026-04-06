fn main() {
    let s = String::from("hello guys 1234");
    borrow_example(&s); // s bị move, không còn dùng được
    println!("{}", s); // lỗi biên dịch
}

// fn takes_ownership(s: String) {
//     println!("{}", s);
// }

fn borrow_example(s: &String) {
    println!("{}", s); // borrow, không move
}