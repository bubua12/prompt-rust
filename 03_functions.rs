// ============================================
// 03. Rust 函数 (Functions)
// ============================================

fn main() {
    println!("=== Rust 函数学习 ===\n");

    // 1. 基本函数调用
    println!("1. 基本函数调用:");
    say_hello();
    
    // 2. 带参数的函数
    println!("\n2. 带参数的函数:");
    greet("Alice");
    print_labeled_measurement(5, 'h');

    // 3. 带返回值的函数
    println!("\n3. 带返回值的函数:");
    let sum = add(10, 20);
    println!("   10 + 20 = {}", sum);

    // 4. 表达式和语句
    println!("\n4. 表达式和语句:");
    let result = {
        let x = 3;
        x + 1 // 表达式，没有分号
    };
    println!("   代码块返回值: {}", result);

    // 5. 提前返回
    println!("\n5. 提前返回:");
    println!("   is_even(4): {}", is_even(4));
    println!("   is_even(7): {}", is_even(7));

    // 6. 多个返回值（使用元组）
    println!("\n6. 多个返回值:");
    let (quotient, remainder) = divide(17, 5);
    println!("   17 ÷ 5 = {} 余 {}", quotient, remainder);

    // 7. 函数作为参数
    println!("\n7. 函数作为参数:");
    apply_operation(10, 5, add);
    apply_operation(10, 5, subtract);

    // 8. 闭包 (Closures)
    println!("\n8. 闭包:");
    let multiply = |x: i32, y: i32| x * y;
    println!("   闭包计算 3 * 4 = {}", multiply(3, 4));
    
    // 捕获环境变量的闭包
    let factor = 2;
    let scale = |x: i32| x * factor;
    println!("   捕获变量的闭包: scale(5) = {}", scale(5));

    // 9. 高阶函数
    println!("\n9. 高阶函数:");
    let doubled = map_value(5, |x| x * 2);
    println!("   map_value(5, |x| x * 2) = {}", doubled);

    // 10. 发散函数 (永不返回)
    println!("\n10. 发散函数:");
    println!("   发散函数类型为 '!'，表示永不返回");
    // panic_function(); // 取消注释会导致程序崩溃

    // 11. 方法和关联函数
    println!("\n11. 方法和关联函数:");
    let rect = Rectangle { width: 30, height: 50 };
    println!("   矩形面积: {}", rect.area());
    println!("   矩形是正方形吗? {}", rect.is_square());
    
    let square = Rectangle::square(25);
    println!("   正方形面积: {}", square.area());
}

// 1. 无参数无返回值的函数
fn say_hello() {
    println!("   你好，世界！");
}

// 2. 带参数的函数
fn greet(name: &str) {
    println!("   你好, {}!", name);
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("   测量值: {}{}", value, unit_label);
}

// 3. 带返回值的函数
fn add(a: i32, b: i32) -> i32 {
    a + b // 最后一个表达式作为返回值（没有分号）
}

// 也可以使用 return 关键字
fn subtract(a: i32, b: i32) -> i32 {
    return a - b; // 显式返回
}

// 4. 提前返回
fn is_even(num: i32) -> bool {
    if num % 2 == 0 {
        return true; // 提前返回
    }
    false
}

// 5. 返回元组（多个值）
fn divide(dividend: i32, divisor: i32) -> (i32, i32) {
    let quotient = dividend / divisor;
    let remainder = dividend % divisor;
    (quotient, remainder)
}

// 6. 函数指针作为参数
fn apply_operation(a: i32, b: i32, op: fn(i32, i32) -> i32) {
    let result = op(a, b);
    println!("   运算结果: {}", result);
}

// 7. 泛型函数
fn map_value<T, F>(value: T, f: F) -> T
where
    F: Fn(T) -> T,
{
    f(value)
}

// 8. 发散函数（永不返回）
#[allow(dead_code)]
fn panic_function() -> ! {
    panic!("这个函数会崩溃!");
}

// 9. 结构体和方法
struct Rectangle {
    width: u32,
    height: u32,
}

// impl 块定义方法
impl Rectangle {
    // 方法 (第一个参数是 self)
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn is_square(&self) -> bool {
        self.width == self.height
    }

    // 关联函数 (没有 self 参数，类似于静态方法)
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

// 10. 递归函数
#[allow(dead_code)]
fn factorial(n: u32) -> u32 {
    if n == 0 {
        1
    } else {
        n * factorial(n - 1)
    }
}

// 11. 内联函数
#[inline]
fn inline_add(a: i32, b: i32) -> i32 {
    a + b
}
