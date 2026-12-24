# 安全代码

```rust title="safety.rs" {2}
fn check(seatbelt: bool) {
    let ready = seatbelt && true;
    println!("ready = {ready}");
}
```

```rust {1,3} title="route.rs"
let start = 0;
let middle = 1;
let end = 2;
```

```rust title="notes.rs"
fn main() {}
```
