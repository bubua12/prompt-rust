// ============================================
// 04. Rust 流程控制 (Control Flow)
// ============================================

fn main() {
    println!("=== Rust 流程控制学习 ===\n");

    // ========== if 表达式 ==========
    println!("1. if 表达式:");
    
    let number = 6;
    if number < 5 {
        println!("   条件为真");
    } else {
        println!("   条件为假");
    }

    // if-else if-else
    println!("\n2. if-else if-else:");
    let score = 85;
    if score >= 90 {
        println!("   优秀");
    } else if score >= 75 {
        println!("   良好");
    } else if score >= 60 {
        println!("   及格");
    } else {
        println!("   不及格");
    }

    // if 作为表达式
    println!("\n3. if 作为表达式:");
    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("   number 的值是: {}", number);

    // ========== loop 循环 ==========
    println!("\n4. loop 循环 (无限循环):");
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 5 {
            break counter * 2; // 从 loop 返回值
        }
    };
    println!("   loop 返回的结果: {}", result);

    // loop 标签 (用于嵌套循环)
    println!("\n5. loop 标签:");
    let mut count = 0;
    'outer: loop {
        let mut remaining = 10;
        loop {
            if remaining == 9 {
                break; // 跳出内层循环
            }
            if count == 2 {
                break 'outer; // 跳出外层循环
            }
            remaining -= 1;
        }
        count += 1;
    }
    println!("   嵌套循环结束, count = {}", count);

    // ========== while 循环 ==========
    println!("\n6. while 循环:");
    let mut number = 3;
    while number != 0 {
        println!("   {}!", number);
        number -= 1;
    }
    println!("   起飞！");

    // ========== for 循环 ==========
    println!("\n7. for 循环遍历数组:");
    let arr = [10, 20, 30, 40, 50];
    for element in arr {
        println!("   值是: {}", element);
    }

    // for 循环遍历范围
    println!("\n8. for 循环遍历范围:");
    for i in 1..=5 {
        println!("   i = {}", i);
    }

    // 反向遍历
    println!("\n9. 反向遍历:");
    for i in (1..4).rev() {
        println!("   倒计时: {}", i);
    }

    // 带索引遍历
    println!("\n10. 带索引遍历:");
    let names = vec!["Alice", "Bob", "Charlie"];
    for (index, name) in names.iter().enumerate() {
        println!("   第 {} 个名字: {}", index + 1, name);
    }

    // ========== match 表达式 ==========
    println!("\n11. match 表达式:");
    let number = 3;
    match number {
        1 => println!("   一"),
        2 => println!("   二"),
        3 => println!("   三"),
        _ => println!("   其他数字"), // _ 是通配符
    }

    // match 匹配多个值
    println!("\n12. match 匹配多个值:");
    let day = 3;
    match day {
        1 | 7 => println!("   周末"),
        2..=6 => println!("   工作日"),
        _ => println!("   无效日期"),
    }

    // match 绑定值
    println!("\n13. match 绑定值:");
    let number = Some(7);
    match number {
        Some(n) if n < 5 => println!("   小于 5: {}", n),
        Some(n) if n >= 5 => println!("   大于等于 5: {}", n),
        None => println!("   没有值"),
        _ => println!("   其他"),
    }

    // match 作为表达式
    println!("\n14. match 作为表达式:");
    let boolean = true;
    let binary = match boolean {
        true => 1,
        false => 0,
    };
    println!("   布尔值 {} 对应二进制 {}", boolean, binary);

    // ========== if let 语法糖 ==========
    println!("\n15. if let 语法糖:");
    let favorite_color: Option<&str> = Some("蓝色");
    if let Some(color) = favorite_color {
        println!("   最喜欢的颜色是: {}", color);
    } else {
        println!("   没有最喜欢的颜色");
    }

    // ========== while let 语法糖 ==========
    println!("\n16. while let 语法糖:");
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("   弹出: {}", top);
    }

    // ========== continue 和 break ==========
    println!("\n17. continue 和 break:");
    for i in 1..=10 {
        if i % 2 == 0 {
            continue; // 跳过偶数
        }
        if i > 7 {
            break; // 大于7就停止
        }
        println!("   奇数: {}", i);
    }

    // ========== 范围表达式 ==========
    println!("\n18. 范围表达式:");
    println!("   1..5 (不包含5):");
    for i in 1..5 {
        print!("   {}", i);
    }
    println!("\n   1..=5 (包含5):");
    for i in 1..=5 {
        print!("   {}", i);
    }
    println!();
}

// 辅助函数示例
#[allow(dead_code)]
fn describe_number(n: i32) -> &'static str {
    match n {
        0 => "零",
        1..=9 => "一位数",
        10..=99 => "两位数",
        100..=999 => "三位数",
        _ => "很大的数",
    }
}