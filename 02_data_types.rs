// ============================================
// 02. Rust 数据类型 (Data Types)
// ============================================

fn main() {
    println!("=== Rust 数据类型学习 ===\n");

    // ========== 标量类型 (Scalar Types) ==========
    
    // 1. 整数类型 (Integer Types)
    println!("1. 整数类型:");
    let i8_num: i8 = -128;          // 8位有符号整数: -128 到 127
    let u8_num: u8 = 255;           // 8位无符号整数: 0 到 255
    let i32_num: i32 = -2147483648; // 32位有符号整数 (默认整数类型)
    let u32_num: u32 = 4294967295;  // 32位无符号整数
    let i64_num: i64 = -9223372036854775808;
    let u64_num: u64 = 18446744073709551615;
    let isize_num: isize = -100;    // 取决于系统架构
    let usize_num: usize = 100;     // 取决于系统架构
    
    println!("   i8: {}, u8: {}", i8_num, u8_num);
    println!("   i32: {}, u32: {}", i32_num, u32_num);
    
    // 整数字面值
    let decimal = 98_222;       // 十进制
    let hex = 0xff;             // 十六进制
    let octal = 0o77;           // 八进制
    let binary = 0b1111_0000;   // 二进制
    let byte = b'A';            // 字节(仅限 u8)
    println!("   十进制: {}, 十六进制: {}, 八进制: {}", decimal, hex, octal);
    println!("   二进制: {}, 字节: {}", binary, byte);

    // 2. 浮点数类型 (Floating-Point Types)
    println!("\n2. 浮点数类型:");
    let f32_num: f32 = 3.14;        // 32位浮点数
    let f64_num: f64 = 2.718281828; // 64位浮点数 (默认浮点类型)
    println!("   f32: {}, f64: {}", f32_num, f64_num);

    // 3. 布尔类型 (Boolean Type)
    println!("\n3. 布尔类型:");
    let is_true: bool = true;
    let is_false: bool = false;
    println!("   真: {}, 假: {}", is_true, is_false);

    // 4. 字符类型 (Character Type)
    println!("\n4. 字符类型:");
    let c: char = 'z';
    let emoji: char = '😊';
    let chinese: char = '中';
    println!("   字符: {}, emoji: {}, 中文: {}", c, emoji, chinese);
    println!("   (char 是 Unicode 标量值，占4字节)");

    // ========== 复合类型 (Compound Types) ==========

    // 5. 元组类型 (Tuple Type)
    println!("\n5. 元组类型:");
    let tuple: (i32, f64, char) = (500, 6.4, 'x');
    println!("   完整元组: {:?}", tuple);
    
    // 解构元组
    let (x, y, z) = tuple;
    println!("   解构: x={}, y={}, z={}", x, y, z);
    
    // 通过索引访问
    let first = tuple.0;
    let second = tuple.1;
    println!("   索引访问: first={}, second={}", first, second);
    
    // 单元类型 (Unit Type) - 空元组
    let unit: () = ();
    println!("   单元类型: {:?}", unit);

    // 6. 数组类型 (Array Type)
    println!("\n6. 数组类型:");
    let array: [i32; 5] = [1, 2, 3, 4, 5];
    println!("   数组: {:?}", array);
    println!("   第一个元素: {}", array[0]);
    println!("   数组长度: {}", array.len());
    
    // 初始化相同值的数组
    let same_value = [3; 5]; // [3, 3, 3, 3, 3]
    println!("   相同值数组: {:?}", same_value);

    // 7. 字符串类型 (String Types)
    println!("\n7. 字符串类型:");
    let string_literal: &str = "字符串字面值";  // 字符串切片 (不可变)
    let string_object: String = String::from("String 对象"); // 可变字符串
    println!("   &str: {}", string_literal);
    println!("   String: {}", string_object);

    // 8. 切片类型 (Slice Type)
    println!("\n8. 切片类型:");
    let arr = [1, 2, 3, 4, 5];
    let slice: &[i32] = &arr[1..4]; // 包含索引1,2,3
    println!("   数组: {:?}", arr);
    println!("   切片 [1..4]: {:?}", slice);

    // 9. 类型转换
    println!("\n9. 类型转换:");
    let int_value = 42;
    let float_value = int_value as f64;
    let char_value = 65u8 as char; // ASCII 'A'
    println!("   i32 转 f64: {} -> {}", int_value, float_value);
    println!("   u8 转 char: 65 -> {}", char_value);

    // 10. Option 类型 (用于表示可能为空的值)
    println!("\n10. Option 类型:");
    let some_number: Option<i32> = Some(5);
    let no_number: Option<i32> = None;
    println!("   Some: {:?}, None: {:?}", some_number, no_number);

    // 11. Result 类型 (用于错误处理)
    println!("\n11. Result 类型:");
    let success: Result<i32, &str> = Ok(10);
    let failure: Result<i32, &str> = Err("出错了");
    println!("   Ok: {:?}, Err: {:?}", success, failure);
}
