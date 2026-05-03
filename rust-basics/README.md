# Rust Basics

Ghi chú học Rust cơ bản. Mỗi file trong `examples/` là một bài học độc lập.

## Tài liệu

- [Ghi chú về Cargo](docs/cargo.md)

## Thứ tự đọc

| # | File | Chủ đề |
|---|------|--------|
| 1 | `examples/ex01_hello.rs` | Hello World, cấu trúc cơ bản |
| 2 | `examples/ex02_mutable.rs` | Biến, mut, kiểu dữ liệu |
| 3 | `examples/ex03_ownership.rs` | Ownership, borrow, move |
| 4 | `examples/ex04_struct_impl.rs` | Struct và impl method |
| 5 | `examples/ex05_enum_match.rs` | Enum và pattern matching |
| 6 | `examples/ex06_thread_channel.rs` | Thread và channel cơ bản |
| 7 | `examples/ex07_thread_channel_p2.rs` | Thread và channel nâng cao |
| 8 | `examples/ex08_async_await.rs` | Async/Await + Tokio (xem thêm `ex08_async_await.md`) |

## Cách chạy

```bash
cargo run --example ex01_hello
cargo run --example ex03_ownership
# ...
```
