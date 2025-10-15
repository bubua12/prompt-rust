// ============================================
// 05. Rust 所有权 (Ownership)
// ============================================

fn main() {
    println!("=== Rust 所有权学习 ===\n");

    // ========== 所有权规则 ==========
    // 1. Rust 中的每一个值都有一个所有者（owner）
    // 2. 值在任一时刻有且只有一个所有者
    // 3. 当所有者离开作用域，这个值将被丢弃

    // 1. 变量作用域
    println!("1. 变量作用域:");
    {
        let s = "hello"; // s 在此处有效
        println!("   s = {}", s);
    } // s 的作用域结束，变量失效
    // println!("{}", s); // 错误！s 已超出作用域

    // 2. String 类型 (堆上的数据)
    println!("\n2. String 类型:");
    let mut s = String::from("hello");
    s.push_str(", world!"); // String 可以修改
    println!("   {}", s);

    // 3. 移动 (Move) - 所有权转移
    println!("\n3. 移动 (Move):");
    let s1 = String::from("hello");
    let s2 = s1; // s1 的所有权移动给 s2
    println!("   s2 = {}", s2);
    // println!("{}", s1); // 错误！s1 已失效

    // 4. 克隆 (Clone) - 深拷贝
    println!("\n4. 克隆 (Clone):");
    let s1 = String::from("hello");
    let s2 = s1.clone(); // 深拷贝堆上数据
    println!("   s1 = {}, s2 = {}", s1, s2); // 两个都有效

    // 5. 拷贝 (Copy) - 栈上的数据
    println!("\n5. 拷贝 (Copy):");
    let x = 5;
    let y = x; // 简单类型在栈上，自动拷贝
    println!("   x = {}, y = {}", x, y); // 两个都有效
    
    // 实现了 Copy trait 的类型：
    // - 所有整数类型
    // - 布尔类型
    // - 所有浮点数类型
    // - 字符类型
    // - 元组（当其包含的类型都实现 Copy 时）

    // 6. 所有权与函数
    println!("\n6. 所有权与函数:");
    let s = String::from("hello");
    takes_ownership(s); // s 的所有权移动到函数里
    // println!("{}", s); // 错误！s 已失效

    let x = 5;
    makes_copy(x); // x 是 Copy 类型，传递的是拷贝
    println!("   x 仍然有效: {}", x);

    // 7. 返回值与所有权
    println!("\n7. 返回值与所有权:");
    let s1 = gives_ownership(); // 函数返回值移动给 s1
    println!("   s1 = {}", s1);

    let s2 = String::from("hello");
    let s3 = takes_and_gives_back(s2); // s2 移入函数，返回值移给 s3
    println!("   s3 = {}", s3);
    // println!("{}", s2); // 错误！s2 已失效

    // 8. 返回多个值
    println!("\n8. 返回多个值:");
    let s1 = String::from("hello");
    let (s2, len) = calculate_length(s1);
    println!("   '{}' 的长度是 {}", s2, len);

    // ========== 引用与借用 ==========
    
    // 9. 引用 (Reference) - 不获取所有权
    println!("\n9. 引用 (不可变借用):");
    let s1 = String::from("hello");
    let len = calculate_length_ref(&s1); // 传递引用
    println!("   '{}' 的长度是 {}", s1, len); // s1 仍然有效

    // 10. 可变引用 (Mutable Reference)
    println!("\n10. 可变引用:");
    let mut s = String::from("hello");
    change(&mut s);
    println!("   修改后: {}", s);

    // 11. 引用的规则
    println!("\n11. 引用的规则:");
    println!("   - 在任意给定时间，要么只能有一个可变引用");
    println!("   - 要么只能有多个不可变引用");
    println!("   - 引用必须总是有效的");

    // 不能同时有可变和不可变引用
    let mut s = String::from("hello");
    let r1 = &s; // 没问题
    let r2 = &s; // 没问题
    println!("   r1 = {}, r2 = {}", r1, r2);
    // 此处 r1 和 r2 不再使用
    
    let r3 = &mut s; // 没问题
    println!("   r3 = {}", r3);

    // 12. 悬垂引用 (Dangling References)
    println!("\n12. 悬垂引用:");
    println!("   Rust 编译器保证引用永远不会是悬垂的");
    // let reference_to_nothing = dangle(); // 编译错误
    let valid_reference = no_dangle();
    println!("   有效引用: {}", valid_reference);

    // ========== 切片 ==========
    
    // 13. 字符串切片
    println!("\n13. 字符串切片:");
    let s = String::from("hello world");
    let hello = &s[0..5];
    let world = &s[6..11];
    println!("   hello = {}, world = {}", hello, world);

    // 切片语法糖
    let s = String::from("hello");
    let slice1 = &s[0..2];
    let slice2 = &s[..2]; // 等价于上面
    let slice3 = &s[3..];
    let slice4 = &s[..]; // 完整切片
    println!("   [0..2] = {}, [..2] = {}", slice1, slice2);
    println!("   [3..] = {}, [..] = {}", slice3, slice4);

    // 14. 字符串字面值就是切片
    println!("\n14. 字符串字面值是切片:");
    let s: &str = "Hello, world!"; // 类型是 &str
    println!("   {}", s);

    // 15. 数组切片
    println!("\n15. 数组切片:");
    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3];
    println!("   数组: {:?}", a);
    println!("   切片 [1..3]: {:?}", slice);
    assert_eq!(slice, &[2, 3]);

    // 16. 使用切片的函数
    println!("\n16. 使用切片的函数:");
    let s = String::from("hello world");
    let word = first_word(&s);
    println!("   第一个单词: {}", word);

    let literal = "hello world";
    let word = first_word(literal);
    println!("   字面值第一个单词: {}", word);
}

// 获取所有权的函数
fn takes_ownership(some_string: String) {
    println!("   takes_ownership: {}", some_string);
} // some_string 离开作用域，被 drop

// Copy 类型的函数
fn makes_copy(some_integer: i32) {
    println!("   makes_copy: {}", some_integer);
} // some_integer 离开作用域，没有特殊操作

// 返回所有权
fn gives_ownership() -> String {
    let some_string = String::from("yours");
    some_string // 返回值移动给调用者
}

// 获取并返回所有权
fn takes_and_gives_back(a_string: String) -> String {
    a_string // 返回值移动给调用者
}

// 使用元组返回多个值
fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();
    (s, length)
}

// 使用引用，不获取所有权
fn calculate_length_ref(s: &String) -> usize {
    s.len()
} // s 离开作用域，但不拥有所有权，所以不会 drop

// 修改可变引用
fn change(some_string: &mut String) {
    some_string.push_str(", world");
}

// 悬垂引用（编译错误）
// fn dangle() -> &String {
//     let s = String::from("hello");
//     &s // 错误！返回局部变量的引用
// } // s 离开作用域被释放，引用无效

// 正确的做法：返回所有权
fn no_dangle() -> String {
    let s = String::from("hello");
    s // 移动所有权给调用者
}

// 返回字符串的第一个单词
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    
    &s[..]
}
