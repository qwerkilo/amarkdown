# 安全代码

```rust title="safety.rs" {2-4,6}
fn check(seatbelt: bool) {
    let ready = seatbelt && true;
    println!("ready = {ready}");
    verify(ready);
    log(ready);
    finish();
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
