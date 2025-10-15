// ============================================
// 10. Rust 错误处理 (Error Handling)
// ============================================

use std::fs::File;
use std::io::{self, Read, ErrorKind};
use std::error::Error;

fn main() {
    println!("=== Rust 错误处理学习 ===\n");

    // ========== panic! 不可恢复的错误 ==========
    
    println!("1. panic! 宏:");
    println!("   panic! 会导致程序崩溃");
    println!("   示例: panic!(\"crash and burn\");");
    // panic!("crash and burn"); // 取消注释会导致程序崩溃

    // 2. 数组越界会引发 panic
    println!("\n2. 数组越界引发 panic:");
    println!("   访问越界索引会导致 panic");
    // let v = vec![1, 2, 3];
    // v[99]; // 这会 panic

    // ========== Result 可恢复的错误 ==========
    
    println!("\n3. Result 枚举:");
    println!("   enum Result<T, E> {{");
    println!("       Ok(T),");
    println!("       Err(E),");
    println!("   }}");

    // 4. 打开文件示例
    println!("\n4. 打开文件:");
    let file_result = File::open("hello.txt");
    
    match file_result {
        Ok(file) => println!("   成功打开文件: {:?}", file),
        Err(error) => println!("   打开文件失败: {:?}", error),
    }

    // 5. 匹配不同的错误类型
    println!("\n5. 匹配不同的错误类型:");
    let file_result = File::open("hello.txt");
    
    let file = match file_result {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => {
                    println!("   文件不存在，已创建");
                    fc
                }
                Err(e) => panic!("创建文件失败: {:?}", e),
            },
            other_error => {
                panic!("打开文件时出现其他错误: {:?}", other_error)
            }
        },
    };
    println!("   文件句柄: {:?}", file);

    // 6. 使用闭包简化错误处理
    println!("\n6. 使用 unwrap_or_else:");
    let _file = File::open("hello.txt").unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            println!("   文件不存在，使用闭包创建");
            File::create("hello.txt").unwrap_or_else(|error| {
                panic!("创建文件失败: {:?}", error);
            })
        } else {
            panic!("打开文件失败: {:?}", error);
        }
    });

    // ========== unwrap 和 expect ==========
    
    println!("\n7. unwrap:");
    println!("   如果 Result 是 Ok，返回值；如果是 Err，调用 panic!");
    // let f = File::open("nonexistent.txt").unwrap(); // 会 panic

    println!("\n8. expect:");
    println!("   类似 unwrap，但可以自定义错误消息");
    // let f = File::open("nonexistent.txt")
    //     .expect("无法打开文件"); // 会 panic，显示自定义消息

    // ========== 传播错误 ==========
    
    println!("\n9. 传播错误:");
    match read_username_from_file() {
        Ok(username) => println!("   读取的用户名: {}", username),
        Err(e) => println!("   读取失败: {}", e),
    }

    // 10. 使用 ? 运算符简化
    println!("\n10. 使用 ? 运算符:");
    match read_username_from_file_short() {
        Ok(username) => println!("   读取的用户名: {}", username),
        Err(e) => println!("   读取失败: {}", e),
    }

    // 11. 更简短的写法
    println!("\n11. 链式调用 ? 运算符:");
    match read_username_from_file_shortest() {
        Ok(username) => println!("   读取的用户名: {}", username),
        Err(e) => println!("   读取失败: {}", e),
    }

    // ========== ? 运算符的使用场景 ==========
    
    println!("\n12. ? 运算符可以用于 Option:");
    let result = last_char_of_first_line("Hello\nWorld");
    match result {
        Some(c) => println!("   第一行的最后一个字符: {}", c),
        None => println!("   没有找到字符"),
    }

    // ========== main 函数返回 Result ==========
    
    println!("\n13. main 函数可以返回 Result:");
    println!("   fn main() -> Result<(), Box<dyn Error>> {{");
    println!("       let f = File::open(\"hello.txt\")?;");
    println!("       Ok(())");
    println!("   }}");

    // ========== 自定义错误类型 ==========
    
    println!("\n14. 自定义错误类型:");
    match parse_positive_number("-5") {
        Ok(num) => println!("   解析成功: {}", num),
        Err(e) => println!("   解析失败: {}", e),
    }

    match parse_positive_number("10") {
        Ok(num) => println!("   解析成功: {}", num),
        Err(e) => println!("   解析失败: {}", e),
    }

    // ========== 何时使用 panic! 何时使用 Result ==========
    
    println!("\n15. 何时使用 panic! vs Result:");
    println!("   使用 panic!:");
    println!("   - 示例、原型代码和测试");
    println!("   - 你比编译器知道更多的情况");
    println!("   - 代码进入了不可能的状态");
    println!();
    println!("   使用 Result:");
    println!("   - 可能失败的操作");
    println!("   - 调用者需要决定如何处理错误");
    println!("   - 需要传播错误");

    // 16. 创建自定义类型进行验证
    println!("\n16. 使用类型系统进行验证:");
    let guess = Guess::new(50);
    println!("   猜测值: {}", guess.value());
    
    // let invalid = Guess::new(200); // 会 panic

    // ========== 清理资源 ==========
    
    println!("\n17. 清理资源:");
    println!("   Rust 没有 finally，但有 Drop trait");
    {
        let _resource = ResourceHolder::new("资源1");
        println!("   使用资源...");
    } // _resource 在此处被自动清理

    // 18. Result 的其他方法
    println!("\n18. Result 的其他实用方法:");
    
    let good_result: Result<i32, &str> = Ok(10);
    let bad_result: Result<i32, &str> = Err("出错了");
    
    println!("   is_ok(): {}", good_result.is_ok());
    println!("   is_err(): {}", bad_result.is_err());
    println!("   unwrap_or(0): {}", bad_result.unwrap_or(0));
    println!("   unwrap_or_default(): {}", bad_result.unwrap_or_default());
    
    let mapped = good_result.map(|x| x * 2);
    println!("   map(|x| x * 2): {:?}", mapped);
    
    let and_then_result = good_result.and_then(|x| Ok(x * 3));
    println!("   and_then(|x| Ok(x * 3)): {:?}", and_then_result);

    println!("\n错误处理学习完成！");
}

// ========== 传播错误的函数 ==========

// 完整的错误传播
fn read_username_from_file() -> Result<String, io::Error> {
    let file_result = File::open("username.txt");

    let mut file = match file_result {
        Ok(file) => file,
        Err(e) => return Err(e), // 提前返回错误
    };

    let mut username = String::new();

    match file.read_to_string(&mut username) {
        Ok(_) => Ok(username),
        Err(e) => Err(e), // 返回错误
    }
}

// 使用 ? 运算符简化
fn read_username_from_file_short() -> Result<String, io::Error> {
    let mut file = File::open("username.txt")?; // ? 会自动传播错误
    let mut username = String::new();
    file.read_to_string(&mut username)?;
    Ok(username)
}

// 更简短的版本
fn read_username_from_file_shortest() -> Result<String, io::Error> {
    let mut username = String::new();
    File::open("username.txt")?.read_to_string(&mut username)?;
    Ok(username)
}

// 最简版本（使用标准库函数）
#[allow(dead_code)]
fn read_username_from_file_ultra_short() -> Result<String, io::Error> {
    std::fs::read_to_string("username.txt")
}

// ========== ? 用于 Option ==========

fn last_char_of_first_line(text: &str) -> Option<char> {
    text.lines().next()?.chars().last()
}

// ========== 自定义错误类型 ==========

use std::fmt;

#[derive(Debug)]
enum ParseError {
    InvalidNumber(std::num::ParseIntError),
    NegativeNumber,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::InvalidNumber(e) => write!(f, "无效的数字: {}", e),
            ParseError::NegativeNumber => write!(f, "数字不能为负"),
        }
    }
}

impl Error for ParseError {}

impl From<std::num::ParseIntError> for ParseError {
    fn from(err: std::num::ParseIntError) -> ParseError {
        ParseError::InvalidNumber(err)
    }
}

fn parse_positive_number(s: &str) -> Result<i32, ParseError> {
    let num: i32 = s.parse()?; // ? 会自动调用 From trait
    
    if num < 0 {
        return Err(ParseError::NegativeNumber);
    }
    
    Ok(num)
}

// ========== 使用类型系统进行验证 ==========

pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 || value > 100 {
            panic!("猜测值必须在 1 到 100 之间，得到 {}", value);
        }

        Guess { value }
    }

    pub fn value(&self) -> i32 {
        self.value
    }
}

// ========== Drop trait 示例 ==========

struct ResourceHolder {
    name: String,
}

impl ResourceHolder {
    fn new(name: &str) -> ResourceHolder {
        println!("   获取 {}", name);
        ResourceHolder {
            name: String::from(name),
        }
    }
}

impl Drop for ResourceHolder {
    fn drop(&mut self) {
        println!("   释放 {}", self.name);
    }
}
