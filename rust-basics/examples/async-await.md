## Async/Await + Tokio (Rust)

### 1. async fn là gì?
- Không trả kết quả ngay
- Trả về một **Future** (công việc sẽ hoàn thành trong tương lai)

```rust
async fn fetch_data() -> String {
    "data".to_string()
}
```

---

### 2. Future là gì?
- Là "lời hứa" sẽ có kết quả sau
- Gọi async fn **chưa chạy gì cả**, chỉ tạo ra Future

```rust
let f = fetch_data(); // chưa phải String, chưa chạy gì
```

---

### 3. .await là gì?
- Bắt đầu chạy Future và chờ kết quả
- Trong lúc chờ, **nhường runtime cho task khác** chạy (không lãng phí)

```rust
let result = fetch_data().await; // bây giờ mới chạy, result là String
```

---

### 4. #[tokio::main]
- Tạo runtime để chạy async
- Rust không có runtime sẵn → cần Tokio (hoặc runtime khác)

```rust
#[tokio::main]
async fn main() { }
```

---

### 5. Async vs Thread

| | Thread | Async |
|---|--------|-------|
| Tạo mới | Nặng (~MB stack) | Nhẹ (~vài trăm bytes) |
| Khi chờ I/O | Block cả thread | Nhường cho task khác |
| Số lượng | Vài trăm ~ vài nghìn | Hàng triệu task |

---

### 6. Blocking vs Async

```rust
std::thread::sleep(...)       // block thread, không ai chạy được
tokio::time::sleep(...).await // nhường runtime, task khác vẫn chạy
```

---

### 7. Flow thật

```rust
let future = fetch_data();     // 1. tạo Future, chưa chạy
let result = future.await;     // 2. chạy và đợi kết quả
```

---

### 8. Chạy song song với tokio::join!

```rust
// Tuần tự: 1s + 2s = 3 giây
let user = fetch_user().await;
let email = fetch_email().await;

// Song song: max(1s, 2s) = 2 giây
let (user, email) = tokio::join!(fetch_user(), fetch_email());
```

---

### 9. Khi nào dùng async?

**Dùng khi:** gọi API, network, database, đọc file — nhiều task chờ I/O cùng lúc

**Không dùng khi:** tính toán nặng CPU — dùng thread thường hoặc rayon

---

### 10. So sánh với Python

| | Python | Rust |
|---|--------|------|
| Cú pháp | `async def` / `await` | `async fn` / `.await` |
| Runtime | `asyncio` (có sẵn) | `tokio` (phải cài) |
| Threading | Single-thread (GIL) | Multi-thread |

---

### Câu chốt

- `async fn` → trả về Future (chưa chạy)
- `.await` → chạy Future và lấy kết quả
- `tokio` → runtime, bộ máy chạy Future
- Async = tốt cho I/O, không block, chạy được hàng triệu task
