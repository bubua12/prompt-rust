// ============================================
// 07. Rust 枚举和模式匹配 (Enums and Pattern Matching)
// ============================================

// 1. 基本枚举定义
#[derive(Debug)]
enum IpAddrKind {
    V4,
    V6,
}

// 2. 枚举可以包含数据
#[derive(Debug)]
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

// 3. 枚举的不同成员可以有不同的类型和数据量
#[derive(Debug)]
enum Message {
    Quit,                       // 没有关联数据
    Move { x: i32, y: i32 },    // 匿名结构体
    Write(String),              // 包含 String
    ChangeColor(i32, i32, i32), // 包含三个 i32
}

// 4. 枚举也可以定义方法
impl Message {
    fn call(&self) {
        match self {
            Message::Quit => println!("   Quit 消息"),
            Message::Move { x, y } => println!("   移动到 ({}, {})", x, y),
            Message::Write(text) => println!("   写入: {}", text),
            Message::ChangeColor(r, g, b) => {
                println!("   改变颜色为 RGB({}, {}, {})", r, g, b)
            }
        }
    }
}

// 5. Option 枚举 - Rust 标准库中最常用的枚举
// enum Option<T> {
//     Some(T),
//     None,
// }

// 6. Result 枚举 - 用于错误处理
// enum Result<T, E> {
//     Ok(T),
//     Err(E),
// }

// 7. 自定义枚举示例
#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
    California,
    // ... 等等
}

fn main() {
    println!("=== Rust 枚举和模式匹配学习 ===\n");

    // 1. 创建枚举值
    println!("1. 创建枚举值:");
    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;
    println!("   {:?}, {:?}", four, six);

    // 2. 带数据的枚举
    println!("\n2. 带数据的枚举:");
    let home = IpAddr::V4(127, 0, 0, 1);
    let loopback = IpAddr::V6(String::from("::1"));
    println!("   家庭地址: {:?}", home);
    println!("   环回地址: {:?}", loopback);

    // 3. 不同类型的枚举成员
    println!("\n3. 不同类型的枚举成员:");
    let m1 = Message::Quit;
    let m2 = Message::Move { x: 10, y: 20 };
    let m3 = Message::Write(String::from("hello"));
    let m4 = Message::ChangeColor(255, 0, 0);
    
    m1.call();
    m2.call();
    m3.call();
    m4.call();

    // ========== Option 枚举 ==========
    
    println!("\n4. Option 枚举:");
    let some_number = Some(5);
    let some_string = Some("a string");
    let absent_number: Option<i32> = None;
    
    println!("   Some(5): {:?}", some_number);
    println!("   Some(\"a string\"): {:?}", some_string);
    println!("   None: {:?}", absent_number);

    // 5. Option 的使用
    println!("\n5. Option 的使用:");
    let x: i32 = 5;
    let y: Option<i32> = Some(5);
    // let sum = x + y; // 错误！不能直接相加
    
    // 需要先处理 Option
    match y {
        Some(i) => println!("   {} + {} = {}", x, i, x + i),
        None => println!("   y 是 None"),
    }

    // ========== match 表达式 ==========
    
    println!("\n6. match 表达式:");
    let penny = Coin::Penny;
    let dime = Coin::Dime;
    let quarter = Coin::Quarter(UsState::Alaska);
    
    println!("   便士值 {} 美分", value_in_cents(penny));
    println!("   一角硬币值 {} 美分", value_in_cents(dime));
    println!("   25美分硬币值 {} 美分", value_in_cents(quarter));

    // 7. 匹配 Option<T>
    println!("\n7. 匹配 Option<T>:");
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
    println!("   plus_one(Some(5)) = {:?}", six);
    println!("   plus_one(None) = {:?}", none);

    // 8. 通配模式和 _ 占位符
    println!("\n8. 通配模式:");
    let dice_roll = 9;
    match dice_roll {
        3 => println!("   掷出了 3，获得特殊奖励"),
        7 => println!("   掷出了 7，失去特殊奖励"),
        other => println!("   掷出了 {}，移动 {} 步", other, other),
    }
    
    let dice_roll = 5;
    match dice_roll {
        3 => println!("   掷出了 3"),
        7 => println!("   掷出了 7"),
        _ => println!("   其他数字，什么也不做"), // _ 忽略值
    }

    // ========== if let 简洁控制流 ==========
    
    println!("\n9. if let 语法:");
    let config_max = Some(3u8);
    
    // 使用 match
    match config_max {
        Some(max) => println!("   最大值是 {}", max),
        _ => (),
    }
    
    // 使用 if let（更简洁）
    if let Some(max) = config_max {
        println!("   if let: 最大值是 {}", max);
    }

    // 10. if let 与 else
    println!("\n10. if let 与 else:");
    let mut count = 0;
    let coin = Coin::Quarter(UsState::Alabama);
    
    if let Coin::Quarter(state) = coin {
        println!("   25美分硬币来自 {:?}!", state);
    } else {
        count += 1;
        println!("   不是25美分硬币，计数: {}", count);
    }

    // ========== while let 条件循环 ==========
    
    println!("\n11. while let 条件循环:");
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("   弹出: {}", top);
    }

    // ========== let 模式匹配 ==========
    
    println!("\n12. let 模式匹配:");
    let (x, y, z) = (1, 2, 3);
    println!("   x = {}, y = {}, z = {}", x, y, z);

    // ========== 函数参数中的模式 ==========
    
    println!("\n13. 函数参数中的模式:");
    let point = (3, 5);
    print_coordinates(&point);

    // ========== 复杂的模式匹配 ==========
    
    println!("\n14. 复杂的模式匹配:");
    
    // 匹配字面值
    let x = 1;
    match x {
        1 => println!("   一"),
        2 => println!("   二"),
        _ => println!("   其他"),
    }

    // 匹配多个模式
    let x = 1;
    match x {
        1 | 2 => println!("   一或二"),
        3 => println!("   三"),
        _ => println!("   其他"),
    }

    // 匹配范围
    let x = 5;
    match x {
        1..=5 => println!("   1 到 5"),
        _ => println!("   其他"),
    }

    // 解构结构体
    let p = Point { x: 0, y: 7 };
    match p {
        Point { x, y: 0 } => println!("   在 x 轴上，x = {}", x),
        Point { x: 0, y } => println!("   在 y 轴上，y = {}", y),
        Point { x, y } => println!("   不在坐标轴上: ({}, {})", x, y),
    }

    // 忽略部分值
    let numbers = (2, 4, 8, 16, 32);
    match numbers {
        (first, _, third, _, fifth) => {
            println!("   匹配的数字: {}, {}, {}", first, third, fifth);
        }
    }

    // 使用 @ 绑定
    println!("\n15. @ 绑定:");
    let msg = MessageWithId::Hello { id: 5 };
    match msg {
        MessageWithId::Hello {
            id: id_variable @ 3..=7,
        } => println!("   在范围内的 id: {}", id_variable),
        MessageWithId::Hello { id: 10..=12 } => {
            println!("   在另一个范围内")
        }
        MessageWithId::Hello { id } => println!("   其他 id: {}", id),
    }

    // 匹配守卫
    println!("\n16. 匹配守卫:");
    let num = Some(4);
    match num {
        Some(x) if x < 5 => println!("   小于 5: {}", x),
        Some(x) => println!("   {}", x),
        None => (),
    }
}

// 根据硬币返回美分值
fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("   幸运便士！");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("   25美分硬币来自 {:?}", state);
            25
        }
    }
}

// Option<i32> 加一
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

// 打印坐标
fn print_coordinates(&(x, y): &(i32, i32)) {
    println!("   当前位置: ({}, {})", x, y);
}

// 用于模式匹配的结构体
struct Point {
    x: i32,
    y: i32,
}

// 带 @ 绑定的枚举
enum MessageWithId {
    Hello { id: i32 },
}
