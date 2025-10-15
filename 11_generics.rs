// ============================================
// 11. Rust 泛型 (Generics)
// ============================================

use std::fmt::Display;

fn main() {
    println!("=== Rust 泛型学习 ===\n");

    // ========== 泛型函数 ==========
    
    println!("1. 泛型函数:");
    let number_list = vec![34, 50, 25, 100, 65];
    let result = largest(&number_list);
    println!("   最大的数字是 {}", result);

    let char_list = vec!['y', 'm', 'a', 'q'];
    let result = largest(&char_list);
    println!("   最大的字符是 {}", result);

    // 2. 多个泛型参数
    println!("\n2. 多个泛型参数:");
    let p1 = Point { x: 5, y: 10 };
    let p2 = Point { x: 1.0, y: 4.0 };
    println!("   整数点: ({}, {})", p1.x, p1.y);
    println!("   浮点数点: ({}, {})", p2.x, p2.y);

    let p3 = MixedPoint { x: 5, y: 4.0 };
    println!("   混合点: ({}, {})", p3.x, p3.y);

    // ========== 泛型结构体方法 ==========
    
    println!("\n3. 泛型结构体方法:");
    let p = Point { x: 5, y: 10 };
    println!("   x 坐标: {}", p.x());
    
    let p1 = Point { x: 5, y: 10.4 };
    let p2 = Point { x: "Hello", y: 'c' };
    let p3 = p1.mixup(p2);
    println!("   混合后: x = {}, y = {}", p3.x, p3.y);

    // ========== 具体类型的方法 ==========
    
    println!("\n4. 只为特定类型实现方法:");
    let p = Point { x: 5.0, y: 10.0 };
    println!("   距离原点的距离: {}", p.distance_from_origin());

    // ========== 泛型枚举 ==========
    
    println!("\n5. 泛型枚举:");
    let some_number = Option::Some(5);
    let some_string = Option::Some("a string");
    let absent_number: Option<i32> = Option::None;
    println!("   Some(5): {:?}", some_number);
    println!("   Some(\"a string\"): {:?}", some_string);
    println!("   None: {:?}", absent_number);

    let success: Result<i32, &str> = Result::Ok(10);
    let failure: Result<i32, &str> = Result::Err("错误");
    println!("   Ok(10): {:?}", success);
    println!("   Err(\"错误\"): {:?}", failure);

    // ========== 泛型性能 ==========
    
    println!("\n6. 泛型性能:");
    println!("   Rust 通过单态化实现泛型");
    println!("   编译时会为每个具体类型生成特定代码");
    println!("   因此，泛型没有运行时性能损失！");

    let integer = Some(5);
    let float = Some(5.0);
    println!("   整数 Option: {:?}", integer);
    println!("   浮点数 Option: {:?}", float);
    println!("   编译后会生成两个不同的版本");

    // ========== 复杂泛型示例 ==========
    
    println!("\n7. 包装器类型:");
    let wrapper = Wrapper::new(42);
    println!("   包装的值: {}", wrapper.get());

    let wrapper2 = Wrapper::new("Hello");
    println!("   包装的字符串: {}", wrapper2.get());

    // 8. 泛型链表示例
    println!("\n8. 泛型链表:");
    let list = List::Cons(
        1,
        Box::new(List::Cons(
            2,
            Box::new(List::Cons(3, Box::new(List::Nil))),
        )),
    );
    println!("   创建了泛型链表: {:?}", list);

    // 9. 多个泛型类型的结构体
    println!("\n9. 多个泛型类型:");
    let pair = Pair::new(10, 20);
    pair.cmp_display();

    let pair2 = Pair::new("Hello", "World");
    pair2.cmp_display();

    // 10. 泛型 trait 对象
    println!("\n10. 使用泛型实现不同行为:");
    let container1 = Container { value: 42 };
    container1.print_value();

    let container2 = Container { value: "Hello" };
    container2.print_value();
}

// ========== 泛型函数 ==========

// 查找最大值的泛型函数
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

// 多个泛型参数
#[allow(dead_code)]
fn compare<T: PartialOrd, U: Display>(a: T, b: T, msg: U) {
    if a > b {
        println!("{}: a > b", msg);
    } else {
        println!("{}: a <= b", msg);
    }
}

// ========== 泛型结构体 ==========

// 单个泛型参数
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

// 多个泛型参数
#[derive(Debug)]
struct MixedPoint<T, U> {
    x: T,
    y: U,
}

// ========== 泛型方法实现 ==========

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// 为多个泛型类型实现方法
impl<T, U> Point<T> {
    fn mixup<V, W>(self, other: Point<V>) -> Point<T> {
        Point {
            x: self.x,
            y: other.x,
        }
    }
}

// 只为特定类型实现方法
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

// ========== 泛型枚举 ==========

// Option 枚举的实际定义
// enum Option<T> {
//     Some(T),
//     None,
// }

// Result 枚举的实际定义
// enum Result<T, E> {
//     Ok(T),
//     Err(E),
// }

// 自定义泛型枚举
#[derive(Debug)]
enum List<T> {
    Cons(T, Box<List<T>>),
    Nil,
}

// ========== 包装器类型 ==========

struct Wrapper<T> {
    value: T,
}

impl<T> Wrapper<T> {
    fn new(value: T) -> Self {
        Wrapper { value }
    }

    fn get(&self) -> &T {
        &self.value
    }
}

// ========== Pair 示例 ==========

struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    fn new(first: T, second: T) -> Self {
        Pair { first, second }
    }
}

// 只有当 T 实现了 Display 和 PartialOrd 时才实现这个方法
impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.first >= self.second {
            println!("   最大的成员是 first = {}", self.first);
        } else {
            println!("   最大的成员是 second = {}", self.second);
        }
    }
}

// ========== Container 示例 ==========

struct Container<T> {
    value: T,
}

impl<T: Display> Container<T> {
    fn print_value(&self) {
        println!("   容器中的值: {}", self.value);
    }
}

// ========== 泛型常量 ==========

#[allow(dead_code)]
struct ArrayWrapper<T, const N: usize> {
    array: [T; N],
}

#[allow(dead_code)]
impl<T, const N: usize> ArrayWrapper<T, N> {
    fn len(&self) -> usize {
        N
    }
}

// ========== 函数指针与泛型 ==========

#[allow(dead_code)]
fn apply<T, F>(value: T, f: F) -> T
where
    F: Fn(T) -> T,
{
    f(value)
}

// ========== 返回泛型类型 ==========

#[allow(dead_code)]
fn create_pair<T>(first: T, second: T) -> (T, T) {
    (first, second)
}

#[allow(dead_code)]
fn create_option<T>(value: T) -> Option<T> {
    Some(value)
}

// ========== 泛型约束（Trait Bounds）示例 ==========

// 使用 where 子句
#[allow(dead_code)]
fn print_and_compare<T, U>(t: &T, u: &U)
where
    T: Display + PartialOrd,
    U: Display + PartialOrd,
{
    println!("t = {}, u = {}", t, u);
}

// 简化的 trait bound 语法
#[allow(dead_code)]
fn simple_print<T: Display>(t: &T) {
    println!("{}", t);
}

// 多个 trait bounds
#[allow(dead_code)]
fn complex_function<T: Display + Clone, U: Clone + Debug>(t: &T, u: &U) -> i32 {
    println!("{:?}", u);
    println!("{}", t);
    42
}

use std::fmt::Debug;

// impl Trait 语法
#[allow(dead_code)]
fn returns_displayable() -> impl Display {
    "Hello, world!"
}
