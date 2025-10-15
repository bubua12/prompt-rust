// ============================================
// 08. Rust 常见集合 (Common Collections)
// ============================================

use std::collections::HashMap;

fn main() {
    println!("=== Rust 常见集合学习 ===\n");

    // ========== Vector (动态数组) ==========
    
    println!("1. Vector - 创建:");
    // 创建空 vector
    let v1: Vec<i32> = Vec::new();
    println!("   空 vector: {:?}", v1);
    
    // 使用 vec! 宏创建
    let v2 = vec![1, 2, 3];
    println!("   使用宏创建: {:?}", v2);

    println!("\n2. Vector - 添加元素:");
    let mut v = Vec::new();
    v.push(5);
    v.push(6);
    v.push(7);
    v.push(8);
    println!("   添加后: {:?}", v);

    println!("\n3. Vector - 读取元素:");
    let v = vec![1, 2, 3, 4, 5];
    
    // 方法1：索引（会panic如果越界）
    let third = v[2];
    println!("   第三个元素（索引）: {}", third);
    
    // 方法2：get（返回 Option<&T>）
    match v.get(2) {
        Some(third) => println!("   第三个元素（get）: {}", third),
        None => println!("   没有第三个元素"),
    }
    
    // 安全访问
    match v.get(100) {
        Some(value) => println!("   值: {}", value),
        None => println!("   索引 100 越界"),
    }

    println!("\n4. Vector - 遍历:");
    let v = vec![100, 32, 57];
    
    // 不可变遍历
    print!("   不可变遍历: ");
    for i in &v {
        print!("{} ", i);
    }
    println!();
    
    // 可变遍历
    let mut v = vec![100, 32, 57];
    for i in &mut v {
        *i += 50; // 解引用并修改
    }
    println!("   修改后: {:?}", v);

    println!("\n5. Vector - 使用枚举存储多种类型:");
    #[derive(Debug)]
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }
    
    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];
    println!("   表格行: {:#?}", row);

    println!("\n6. Vector - 其他操作:");
    let mut v = vec![1, 2, 3, 4, 5];
    println!("   原始: {:?}", v);
    println!("   长度: {}", v.len());
    println!("   容量: {}", v.capacity());
    println!("   是否为空: {}", v.is_empty());
    
    v.pop();
    println!("   pop 后: {:?}", v);
    
    v.insert(1, 10);
    println!("   在索引 1 插入 10: {:?}", v);
    
    v.remove(1);
    println!("   移除索引 1: {:?}", v);

    // ========== String (字符串) ==========
    
    println!("\n7. String - 创建:");
    let mut s1 = String::new();
    println!("   空字符串: '{}'", s1);
    
    let s2 = "initial contents".to_string();
    let s3 = String::from("initial contents");
    println!("   to_string: {}", s2);
    println!("   String::from: {}", s3);

    println!("\n8. String - 更新:");
    let mut s = String::from("foo");
    s.push_str("bar"); // 追加字符串切片
    println!("   push_str 后: {}", s);
    
    s.push('!'); // 追加单个字符
    println!("   push 后: {}", s);

    println!("\n9. String - 拼接:");
    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let s3 = s1 + &s2; // s1 被移动，不能再使用
    println!("   + 拼接: {}", s3);
    
    // 使用 format! 宏
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");
    let s = format!("{}-{}-{}", s1, s2, s3);
    println!("   format! 宏: {}", s);

    println!("\n10. String - 索引:");
    println!("   Rust 字符串不支持索引！");
    let s = String::from("hello");
    // let h = s[0]; // 错误！
    
    // 原因：字符串是 UTF-8 编码的
    let hello = String::from("你好");
    println!("   '你好' 的字节长度: {}", hello.len()); // 6 字节

    println!("\n11. String - 切片:");
    let hello = "Здравствуйте";
    let s = &hello[0..4]; // 注意：必须是有效的 UTF-8 边界
    println!("   切片 [0..4]: {}", s);

    println!("\n12. String - 遍历:");
    // 遍历字符
    print!("   遍历字符: ");
    for c in "नमस्ते".chars() {
        print!("{} ", c);
    }
    println!();
    
    // 遍历字节
    print!("   遍历字节: ");
    for b in "नमस्ते".bytes() {
        print!("{} ", b);
    }
    println!();

    // ========== HashMap (哈希映射) ==========
    
    println!("\n13. HashMap - 创建:");
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    println!("   scores: {:?}", scores);

    println!("\n14. HashMap - 从 Vec 创建:");
    let teams = vec![String::from("Blue"), String::from("Yellow")];
    let initial_scores = vec![10, 50];
    let scores: HashMap<_, _> = teams.into_iter()
        .zip(initial_scores.into_iter())
        .collect();
    println!("   从 Vec 创建: {:?}", scores);

    println!("\n15. HashMap - 所有权:");
    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");
    let mut map = HashMap::new();
    map.insert(field_name, field_value);
    // field_name 和 field_value 已被移动
    // println!("{}", field_name); // 错误！

    println!("\n16. HashMap - 访问值:");
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    
    let team_name = String::from("Blue");
    let score = scores.get(&team_name);
    match score {
        Some(s) => println!("   Blue 队得分: {}", s),
        None => println!("   未找到分数"),
    }

    println!("\n17. HashMap - 遍历:");
    for (key, value) in &scores {
        println!("   {}: {}", key, value);
    }

    println!("\n18. HashMap - 更新:");
    let mut scores = HashMap::new();
    
    // 覆盖旧值
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Blue"), 25);
    println!("   覆盖后: {:?}", scores);
    
    // 只在键不存在时插入
    scores.entry(String::from("Yellow")).or_insert(50);
    scores.entry(String::from("Blue")).or_insert(50); // 不会插入
    println!("   or_insert 后: {:?}", scores);
    
    // 基于旧值更新
    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    println!("   单词计数: {:?}", map);

    println!("\n19. HashMap - 其他操作:");
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    
    println!("   长度: {}", scores.len());
    println!("   包含 Blue: {}", scores.contains_key("Blue"));
    
    scores.remove("Blue");
    println!("   移除 Blue 后: {:?}", scores);
    
    scores.clear();
    println!("   清空后: {:?}", scores);

    // ========== 其他集合类型 ==========
    
    println!("\n20. VecDeque (双端队列):");
    use std::collections::VecDeque;
    let mut deque: VecDeque<i32> = VecDeque::new();
    deque.push_back(1);
    deque.push_back(2);
    deque.push_front(0);
    println!("   VecDeque: {:?}", deque);
    println!("   pop_front: {:?}", deque.pop_front());
    println!("   pop_back: {:?}", deque.pop_back());

    println!("\n21. HashSet (哈希集合):");
    use std::collections::HashSet;
    let mut books = HashSet::new();
    books.insert("A Song of Ice and Fire");
    books.insert("The Hobbit");
    books.insert("The Hobbit"); // 重复，不会插入
    println!("   书籍数量: {}", books.len());
    println!("   包含 The Hobbit: {}", books.contains("The Hobbit"));

    println!("\n22. BTreeMap (有序映射):");
    use std::collections::BTreeMap;
    let mut map = BTreeMap::new();
    map.insert(3, "c");
    map.insert(1, "a");
    map.insert(2, "b");
    println!("   有序映射: {:?}", map); // 按键排序
}
