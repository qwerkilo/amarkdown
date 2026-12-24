# 山间小记

清晨的雾还没散，石板路上只有我一个人。背包里装着**相机**、地图，还有一杯尚温的茶。走到半山腰回头望，村子的屋顶一层层铺在谷底。

- 三张车票和一张手绘地图
- 备用电池与充电线
- 一小袋盐焗花生

> 山路不赶人，慢慢走就好。

参考链接：[Rune 框架](https://github.com/anomalyco/rune)。

## 行程与花费

| 日期 | 行程 | 花费 |
| --- | --- | --- |
| 第一天 | 进山扎营 | 120 元 |
| 第二天 | 翻过垭口 | 80 元 |
| 第三天 | 下山返程 | 45 元 |

## 日出前的代码

```rust
fn main() {
    let altitude = 1430;
    for step in 0..3 {
        println!("海拔 {} 米", altitude + step * 10);
    }
}
```

```diff
- tent: 1.2 kg
+ tent: 0.9 kg
+ stakes: 4
```

```mermaid
graph LR
  Trail[山路] --> Ridge[垭口]
  Ridge --> Camp[营地]
```

![营地示意](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAARgAAACgCAYAAADXYHMgAAAFFUlEQVR42u3dsW1UQRCA4VcKBVABGQF1kJDRACUgERMRmoQGSIiJEAWQEdME6JCMLMuYw7ezOzvzBX/i5PbtG3/ae5bvjh/fv/yUpIgOmyAJMJIAI0mAkQQYSYCRJMBIAowkwEgSYCQBRhJgJAkwkgAjCTCSBBhJgJEEGEkCjCTASAKMJAFGEmAkAUaSACMJMJIAI0mAkQQYqUPf3j+1D4CRxmBybvYLMNJQVGADGGkqLt2RAYwUjEtnZAAjBcPSGRrASIABjFQBl27IAEaajEsnZAAjuCzApQsygBFgAAMYCTCAkeACGcBIgAGMBBjASIABDGAkwABG6oFLdWQAI8jABTASYAAjAQYwgJEAAxgJMICRIAMXwEiAAYwEGMBIkIELYKRcyHTZU8BIk5HptJ+AkQADGGl3aDruI2CkCch03UPASMHIdN4/wEgB2NgvwEhD0LEPgJEEGEmAkSTAaGSfXz77nb1QWWBevHruxi3EBTIqBcwJlH/lRs7FBTLaHphzYAHNOlwgo22BeQgukAGMABOKC2Tm4gIZbQXMCFwgMxcXyAgwCsUFMkoPzEhcIAMYAQYwhXCBjACjUFwgI8AoFBfIKB0wEbhAZh0ukJETjAAjwFzSh49XbvIiXCCjFsDczA2fi0tmZMwDYIYDA5v5uGRB5r5ZMA8e8oYg03W4ZuOyAplz7rt5aABMJC7/g0ynAasIzCWgwAYwU4GpPGCrcBmNTBQosCkEzAxcRiBTZcBW43IJMitAgQ1gpgKz84BlweVcZLKBApvNgJmJSxQyuwxYNlzuQmYnUGADmKnAZB+yrMBUQQU2yYA5bX5lYDINWVZcuiDTCZu7rvtY9eJdgFk5ZNlx6YZMJWzOvdZj1UI6AjNzyHbBpSsyO2FzyfUdKxa1ApeMyEQOWQQCTx4/+h1gamITcU3HqkXCJW7Qok4ZkcBAZi42s67jWLVgwMQMWuTbmGhgIBODzcq1H6sWD5jxgzYDF8jknoFs6z1WiQiYsYMW/RB2JjCQqdOx6qgFmLHYAEbbAhP14nAZ02xcIKMhwES/OGDy47ISGMgUBWbmArLi8ubda7gkAAYyhYBZsYBMwJxQua+OuGQABjIbA5NhEStx+RcqWcFZjYtTjLYBJgqZCFQyoJPh9OIUo62AGY3MTFRmgjP7nxAzAQMZwCyHJgMqUehkwwUy2hKYh0CTGZRR4ABmf2B2+OtkG2BO3R7mEya3f7YrLP+DzorPaMkKzC7I7PaHA8D8pYrA3CwzLpC52vqZHmCaA7PqE+Z2AGY2MlXeagPmxg3tDMzKj7DcBZgIZKrOU3tg7toUwAAmCpjqb60z4HNkf//aFZidcMmODEDWAXRkfyjWEZjVn/C/IzDXyMAgFz5H9gdk3YDJ8BUiuwJzyi98ro7sT907AbMzLpDRFGBGLxAwgAFMY2CiF9gFmCzfsFgBGMhsDszMBXYApgoukNGDgVm1wOrAZPp+6GrAQCY5MBkWWBmYbF9AXxEYyCQDJtsCAQMYwGwMTPYFVgWmKi6QEWDg0g4YyACmBTAZf/G6AAMZwACmAC5OMfoDzNdPb39m7pxBzn4N13U5vWQ/xewyLxUCTHNcOgIDGcCUAqYjLpARYJrj0h0YyACm1DMYCTCSBBhJgJEEGEkCjCTASBJgJAFGEmAkCTCSACMJMJIEGEmAkQQYSQKMJMBIAowkAUYSYCQBRpIAIwkwkgAjSYCRBBhJgJGkC/sFeVy3qyIAl3oAAAAASUVORK5CYII=)

![丢失的风景](missing-photo.png)

![损坏的图片](data:image/png;base64,AAAA)
