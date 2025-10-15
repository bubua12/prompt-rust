// ============================================
// 01. Rust 变量 (Variables)
// ============================================

fn main() {
    println!("=== Rust 变量学习 ===\n");

    // 1. 不可变变量 (Immutable Variables)
    // 默认情况下，Rust 中的变量是不可变的
    println!("1. 不可变变量:");
    let x = 5;
    println!("   x 的值是: {}", x);
    // x = 6; // 错误！不能对不可变变量二次赋值
    
    // 2. 可变变量 (Mutable Variables)
    // 使用 mut 关键字声明可变变量
    println!("\n2. 可变变量:");
    let mut y = 10;
    println!("   y 的初始值: {}", y);
    y = 15;
    println!("   y 的新值: {}", y);

    // 3. 变量遮蔽 (Shadowing)
    // 可以声明一个与之前变量同名的新变量
    println!("\n3. 变量遮蔽:");
    let z = 20;
    println!("   z 的初始值: {}", z);
    let z = z + 5;
    println!("   遮蔽后 z 的值: {}", z);
    let z = "现在是字符串了"; // 甚至可以改变类型
    println!("   再次遮蔽后 z 的值: {}", z);

    // 4. 常量 (Constants)
    // 常量必须标注类型，且在整个程序生命周期中都有效
    println!("\n4. 常量:");
    const MAX_POINTS: u32 = 100_000;
    println!("   最大分数: {}", MAX_POINTS);

    // 5. 变量命名规范
    println!("\n5. 变量命名规范:");
    let snake_case_variable = "Rust 使用蛇形命名法";
    let _unused_variable = "下划线开头表示未使用的变量";
    println!("   {}", snake_case_variable);

    // 6. 类型推断
    println!("\n6. 类型推断:");
    let inferred = 42; // 自动推断为 i32
    let explicit: i32 = 42; // 显式类型标注
    println!("   推断的值: {}, 显式的值: {}", inferred, explicit);

    // 7. 解构赋值
    println!("\n7. 解构赋值:");
    let (a, b, c) = (1, 2, 3);
    println!("   a={}, b={}, c={}", a, b, c);

    // 8. 变量作用域
    println!("\n8. 变量作用域:");
    {
        let inner = "内部作用域变量";
        println!("   内部: {}", inner);
    } // inner 在这里被销毁
    // println!("{}", inner); // 错误！inner 已超出作用域
    println!("   外部作用域继续执行");
}

// 常量可以在全局作用域声明
const GLOBAL_CONSTANT: &str = "全局常量";

// 静态变量 (Static Variables)
static STATIC_VAR: i32 = 100;
