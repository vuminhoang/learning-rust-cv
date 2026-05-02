// run: cargo run --example ex04_struct_impl

struct Car {
    name: String,
    age: u8,      
    color: String,
    price: f64,
}

impl Car {
    // Hàm này giống như một "phương thức" (method) của đối tượng
    fn greet(&self) {
        println!("Hi, my name is {} and I am {} years old.", self.name, self.age);
    }
}

fn main() {
    // 1. Tạo một "thể hiện" (instance) của struct Car
    let my_car = Car {
        name: String::from("Porsche 911"),
        age: 5,
        color: String::from("Red"),
        price: 200000.0,
    };

    // 2. Gọi hàm greet đã định nghĩa trong phần impl
    my_car.greet();

    // 3. Truy cập trực tiếp vào các thuộc tính
    println!("My car's name is {}.", my_car.name);
    println!("My car's color is {}.", my_car.color);
    println!("My car's price is ${}.", my_car.price);
    println!("My car is {} years old.", my_car.age);

}

// Hiểu đơn giản: struct giống class trong python, nhưng không có kế thừa, chỉ có thể định nghĩa các hàm (method) cho struct thông qua impl, và khi tạo một instance của struct thì có thể gọi các method đã định nghĩa trong impl, cũng như truy cập trực tiếp vào các thuộc tính của struct.
// code trên trong python:
// class Car:
//     # Hàm khởi tạo (tương đương với việc khai báo struct và gán giá trị trong Rust)
//     def __init__(self, name: str, age: int, color: str, price: float):
//         self.name = name
//         self.age = age
//         self.color = color
//         self.price = price

//     # Phương thức (tương đương với phần 'impl' trong Rust)
//     def greet(self):
//         # self trong Python giống hệt &self trong Rust
//         print(f"Hi, my name is {self.name} and I am {self.age} years old.")
