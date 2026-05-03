# Ghi chú về Cargo

Cargo là tool đi kèm hệ sinh thái Rust. Nếu so với Python + uv thì có thể hiểu nhanh thế này:

| Rust / Cargo | Python / uv | Ý nghĩa gần đúng |
|---|---|---|
| `Cargo.toml` | `pyproject.toml` | File khai báo project và dependencies |
| `Cargo.lock` | `uv.lock` | File khóa version chính xác sau khi resolve dependencies |
| `cargo add tokio` | `uv add requests` | Thêm dependency vào project |
| `cargo run` | `uv run ...` | Build nếu cần rồi chạy chương trình |
| `cargo check` | kiểm tra nhanh kiểu build/check | Check lỗi compile nhanh hơn `cargo build` |
| `cargo build` | build package | Build artifact ra thư mục build |
| `target/` | build artifacts/cache | Output sinh ra khi build/check/run |
| `crates.io` | PyPI | Registry package công khai |

Điểm khác quan trọng: Cargo không chỉ quản lý dependency. Nó còn biết cách gọi `rustc`, build binary/library/example/test, resolve features, workspace, profile debug/release. Nói ngắn: uv chủ yếu quản lý môi trường/package Python; Cargo là package manager kiêm build tool chuẩn của Rust.

## Cargo.toml là gì?

`Cargo.toml` là manifest của project Rust. Đây là file mình sửa bằng tay để nói với Cargo:

- package tên gì
- version bao nhiêu
- dùng Rust edition nào
- cần dependency nào
- có feature nào
- build profile/workspace ra sao nếu project lớn hơn

Ví dụ trong repo này:

```toml
[package]
name = "rust-basics"
version = "0.1.0"
edition = "2024"

[dependencies]
tokio = { version = "1.51.0", features = ["full"] }
```

Đọc kiểu người mới:

- `name = "rust-basics"`: tên package/crate.
- `version = "0.1.0"`: version của package mình.
- `edition = "2024"`: dùng Rust edition 2024.
- `tokio = ...`: project dùng crate `tokio`, bật feature `full`.

Lưu ý quan trọng: version trong `Cargo.toml` thường là version requirement, không phải exact pin.

Ví dụ:

```toml
tokio = "1"
```

Nghĩa gần đúng là dùng phiên bản `tokio` tương thích trong major version 1, tức `>=1.0.0, <2.0.0`.

Kể cả:

```toml
tokio = "1.51.0"
```

thì mặc định vẫn là caret requirement, gần tương đương `>=1.51.0, <2.0.0`, chứ không phải khóa cứng đúng `1.51.0`.

Version chính xác đang dùng nằm trong `Cargo.lock`. Nếu thật sự muốn khóa đúng một version trong `Cargo.toml`, dùng exact requirement:

```toml
tokio = "=1.51.0"
```

Tương đương tư duy với uv:

```toml
# Python
[project]
name = "my-app"
dependencies = ["requests"]
```

Nhưng trong Rust, dependency thường là crate, lấy từ `crates.io` nếu không chỉ định `path` hoặc `git`.

## Cargo.lock là gì?

`Cargo.toml` khai báo dependency ở mức mong muốn. `Cargo.lock` ghi lại version chính xác đã được Cargo resolve.

Ví dụ mình viết:

```toml
[dependencies]
tokio = "1"
```

Nó có nghĩa rộng là "dùng tokio major version 1, lấy version compatible". Hôm nay Cargo có thể resolve ra `1.51.0`; sau này có thể có `1.52.0`. `Cargo.lock` sẽ ghi chính xác cây dependency đang dùng để lần sau build lại giống nhau.

Vì vậy:

- Không sửa `Cargo.lock` bằng tay.
- Chạy `cargo update` nếu muốn cập nhật lockfile.
- `cargo build`, `cargo check`, `cargo run` có thể tạo/cập nhật `Cargo.lock` khi cần.

Với app/binary cuối cùng, thường nên commit `Cargo.lock` để build ổn định. Với library cho người khác dùng làm dependency, trước đây hay ignore `Cargo.lock`, nhưng Cargo Book hiện khuyên "khi phân vân thì check `Cargo.lock` vào version control". Repo này hiện đang ignore `Cargo.lock`, nên hiểu là đang đi theo kiểu repo học/library nhẹ. Nếu sau này làm CLI/app thật, nên cân nhắc commit lockfile.

## target/ là gì?

`target/` là thư mục Cargo dùng để chứa build artifacts và intermediate files, ví dụ:

- binary debug
- binary release
- file metadata
- incremental compilation cache
- compiled dependencies
- example binaries

Nó nên được ignore trong Git.

Không nên hiểu `target/` là `.venv` của Rust. Trong Python, `.venv` là môi trường chứa dependencies đã cài. Trong Rust, source/cache registry và git dependencies thường nằm trong Cargo home, mặc định là `~/.cargo`, còn output build nằm trong `target/`.

Trong repo này `.gitignore` đang có:

```gitignore
/target
Cargo.lock
```

`/target` ignore là hợp lý. `Cargo.lock` thì tùy loại project như phần trên.

## Các lệnh hay dùng

Tạo project mới:

```bash
cargo new hello-rust
```

Chạy project chính:

```bash
cargo run
```

Check lỗi compile nhanh, thường dùng trong lúc code:

```bash
cargo check
```

`cargo check` gần như compile project nhưng bỏ qua bước code generation cuối, nên thường nhanh hơn `cargo build`. Vì vậy một số lỗi hoặc diagnostic chỉ phát sinh ở codegen có thể chưa xuất hiện khi chạy `cargo check`.

Build debug:

```bash
cargo build
```

Build release tối ưu hơn:

```bash
cargo build --release
```

Thêm dependency:

```bash
cargo add regex
```

Thêm dependency với feature:

```bash
cargo add tokio -F full
```

Cập nhật dependencies trong `Cargo.lock`:

```bash
cargo update
```

Cập nhật riêng một crate:

```bash
cargo update tokio
```

Xem cây dependency:

```bash
cargo tree
cargo tree -e features
```

`cargo tree` hiển thị dependency graph. `cargo tree -e features` giúp xem feature nào đang bật và chảy qua dependency graph như thế nào.

Tải dependencies trước, hữu ích cho CI/server:

```bash
cargo fetch
```

`cargo fetch` tải trước registry/git dependencies để các lệnh sau có thể chạy offline nếu lockfile không đổi.

Ép Cargo dùng đúng lockfile hiện tại:

```bash
cargo build --locked
```

`--locked` báo lỗi nếu Cargo cần thay đổi `Cargo.lock`.

Build offline:

```bash
cargo build --offline
```

`--offline` không cho Cargo truy cập network, chỉ dùng cache local.

Build vừa locked vừa offline:

```bash
cargo build --frozen
```

`--frozen` tương đương vừa `--locked` vừa `--offline`.

## Chạy examples trong repo này

`cargo run` chạy binary hoặc example của local package. Nếu package có nhiều binary thì cần chỉ định `--bin`. Còn example thì dùng `--example name`.

Các file trong `examples/` là example target. Cargo tự phát hiện chúng, nên có thể chạy bằng tên file không kèm `.rs`.

Ví dụ:

```bash
cargo run --example ex01_hello
cargo run --example ex02_mutable
cargo run --example ex08_async_await
```

Nếu có nhiều binary trong `src/bin/`, chạy bằng:

```bash
cargo run --bin ten_binary
```

Nếu muốn check toàn bộ examples:

```bash
cargo check --examples
```

Tên example lấy từ tên file:

```text
examples/ex01_hello.rs -> cargo run --example ex01_hello
examples/ex08_async_await.rs -> cargo run --example ex08_async_await
```

Vì vậy việc đặt prefix `ex01_`, `ex02_` là hợp lý cho repo học: vừa dễ đọc theo thứ tự, vừa giữ tên target hợp lệ và dễ chạy.

## Crate, package, binary, example

Một vài từ Rust hay gây rối:

- `crate`: đơn vị compile của Rust. Có thể là library crate hoặc binary crate.
- `package`: một project Cargo, có `Cargo.toml`, chứa một hoặc nhiều crate target.
- `binary`: chương trình chạy được, thường từ `src/main.rs` hoặc `src/bin/*.rs`.
- `library`: code để package khác import, thường từ `src/lib.rs`.
- `example`: chương trình mẫu trong `examples/*.rs`, chạy bằng `cargo run --example ten_file`.

Trong repo này, `rust-basics` là một package. Các file `examples/exNN_*.rs` là example targets.

## Features là gì?

Features là cách crate bật/tắt chức năng tùy chọn.

Ví dụ:

```toml
tokio = { version = "1.51.0", features = ["full"] }
```

Nghĩa là dùng `tokio`, bật feature `full`. Nếu không bật feature phù hợp, một số module hoặc macro của crate có thể không dùng được. Với người mới học, cứ hiểu feature giống "extra option" của dependency.

## Workspace là gì?

Workspace dùng khi một repo có nhiều package Rust chung một cây build/dependency.

Ví dụ sau này repo có thể thành:

```text
learning-rust-cv/
  Cargo.toml        # workspace root
  rust-basics/
    Cargo.toml
  image-processing/
    Cargo.toml
```

Khi đó root `Cargo.toml` có thể khai báo:

```toml
[workspace]
members = ["rust-basics", "image-processing"]
```

Workspace giúp dùng chung `target/`, lockfile, và chạy lệnh cho nhiều package.

Một chi tiết nâng cao: với `edition = "2024"`, Cargo mặc định dùng dependency resolver version 3. Resolver này có xét đến `package.rust-version` khi chọn dependency version, hữu ích khi project cần giữ MSRV (Minimum Supported Rust Version) lâu dài.

## Mental model ngắn

Khi đọc project Rust:

1. Mở `Cargo.toml` để biết package tên gì và dùng dependencies nào.
2. Nhìn `src/main.rs` nếu là app chạy được.
3. Nhìn `src/lib.rs` nếu là library.
4. Nhìn `examples/` nếu repo có bài học/demo.
5. Không đọc `target/`.
6. Không sửa `Cargo.lock` bằng tay.

Với repo học này, thứ tự đọc hợp lý là:

1. `README.md`
2. `docs/cargo.md`
3. `examples/ex01_hello.rs`
4. các file `examples/exNN_*.rs` tiếp theo

## Nguồn chính thức

- Cargo Book - Why Cargo Exists: https://doc.rust-lang.org/cargo/guide/why-cargo-exists.html
- Cargo Book - Cargo.toml vs Cargo.lock: https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html
- Cargo Book - Manifest Format: https://doc.rust-lang.org/cargo/reference/manifest.html
- Cargo Book - cargo add: https://doc.rust-lang.org/cargo/commands/cargo-add.html
- Cargo Book - cargo run: https://doc.rust-lang.org/cargo/commands/cargo-run.html
- Cargo Book - cargo check: https://doc.rust-lang.org/cargo/commands/cargo-check.html
- Cargo Book - cargo fetch: https://doc.rust-lang.org/cargo/commands/cargo-fetch.html
- Cargo Book - cargo tree: https://doc.rust-lang.org/cargo/commands/cargo-tree.html
- Cargo Book - Specifying Dependencies: https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html
- Cargo Book - Dependency Resolver: https://doc.rust-lang.org/cargo/reference/resolver.html
- Cargo Book - Cargo Home: https://doc.rust-lang.org/cargo/guide/cargo-home.html
- Cargo Book - Workspaces: https://doc.rust-lang.org/cargo/reference/workspaces.html
- uv docs - Locking and syncing: https://docs.astral.sh/uv/concepts/projects/sync/
