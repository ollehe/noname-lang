# 🧠 *noname*: A Statically Typed Systems Programming Language  
### Design and Implementation Guide  

**Implementation Language:** Rust  
**Backend:** LLVM (via [`inkwell`](https://github.com/TheDan64/inkwell))  
**Version:** Draft 0.1  



**noname** is a low-level, statically typed programming language designed to explore the full architecture of a compiled systems language. 
The goal is two-fold. 
- to understand how a real compiler—from lexer to code generation—works, not to design a new language for production.  
- to get more familiar with Rust

The language is basically a water down version of Rust/C:
```
struct Point {
    x: int64;
    y: int64;
}

def distance(p1: *struct Point, p2: *struct Point) -> double {
    let dx: int64 = p2->x - p1->x;
    let dy: int64 = p2->y - p1->y;
    return sqrt(dx * dx + dy * dy);
}

def main() -> int64 {
    let p: struct Point;
    p.x = 10;
    p.y = 20;
   
    for (let i: int64 = 0; i < 10; i = i + 1) {
        if (p.x > 5) {
            p.x = p.x - 1;
        }
    }
   
    return 0;
}

```

