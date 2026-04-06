# Rust Basics

Ghi chú học Rust cơ bản. Mỗi file trong `examples/` là một bài học độc lập.

## Thứ tự đọc

| # | File | Chủ đề |
|---|------|--------|
| 1 | `examples/hello.rs` | Hello World, cấu trúc cơ bản |
| 2 | `examples/mutable.rs` | Biến, mut, kiểu dữ liệu |
| 3 | `examples/ownership.rs` | Ownership, borrow, move |
| 4 | `examples/struct-impl.rs` | Struct và impl method |
| 5 | `examples/enum-match.rs` | Enum và pattern matching |
| 6 | `examples/thread-channel.rs` | Thread và channel cơ bản |
| 7 | `examples/thread-channel-p2.rs` | Thread và channel nâng cao |
| 8 | `examples/async-await.rs` | Async/Await + Tokio (xem thêm `async-await.md`) |

## Cách chạy

```bash
cargo run --example hello
cargo run --example ownership
# ...
```
