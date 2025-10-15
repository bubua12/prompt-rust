// ============================================
// 06. Rust 结构体 (Structs)
// ============================================

// 1. 基本结构体定义
#[derive(Debug)] // 派生 Debug trait 以便打印
struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

// 2. 元组结构体 (Tuple Structs)
#[derive(Debug)]
struct Color(i32, i32, i32);

#[derive(Debug)]
struct Point(i32, i32, i32);

// 3. 单元结构体 (Unit-Like Structs)
#[derive(Debug)]
struct AlwaysEqual;

// 4. 带有方法的结构体
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

// impl 块定义方法
impl Rectangle {
    // 关联函数（构造函数）
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    // 正方形构造函数
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }

    // 方法（第一个参数是 &self）
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // 方法可以与字段同名
    fn width(&self) -> bool {
        self.width > 0
    }

    // 判断是否能容纳另一个矩形
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    // 可变方法
    fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }

    // 消耗 self 的方法
    fn into_square(self) -> Rectangle {
        let size = self.width.max(self.height);
        Rectangle::square(size)
    }
}

// 可以有多个 impl 块
impl Rectangle {
    fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }
}

// 5. 包含引用的结构体（需要生命周期）
#[derive(Debug)]
struct ImportantExcerpt<'a> {
    part: &'a str,
}

fn main() {
    println!("=== Rust 结构体学习 ===\n");

    // 1. 创建结构体实例
    println!("1. 创建结构体实例:");
    let user1 = User {
        email: String::from("user@example.com"),
        username: String::from("someuser123"),
        active: true,
        sign_in_count: 1,
    };
    println!("   用户名: {}", user1.username);
    println!("   邮箱: {}", user1.email);

    // 2. 可变结构体
    println!("\n2. 可变结构体:");
    let mut user2 = User {
        email: String::from("another@example.com"),
        username: String::from("anotheruser456"),
        active: true,
        sign_in_count: 1,
    };
    user2.email = String::from("newemail@example.com");
    println!("   新邮箱: {}", user2.email);

    // 3. 使用函数创建结构体
    println!("\n3. 使用函数创建结构体:");
    let user3 = build_user(
        String::from("user3@example.com"),
        String::from("user3"),
    );
    println!("   {:?}", user3);

    // 4. 结构体更新语法
    println!("\n4. 结构体更新语法:");
    let user4 = User {
        email: String::from("user4@example.com"),
        ..user3 // 使用 user3 的其他字段
    };
    println!("   user4: {:?}", user4);
    // 注意：user3 中的 String 字段被移动了
    // println!("{}", user3.username); // 错误！

    // 5. 元组结构体
    println!("\n5. 元组结构体:");
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    println!("   黑色: {:?}", black);
    println!("   原点: {:?}", origin);
    println!("   红色分量: {}", black.0);

    // 6. 单元结构体
    println!("\n6. 单元结构体:");
    let subject = AlwaysEqual;
    println!("   单元结构体: {:?}", subject);

    // 7. 调用方法
    println!("\n7. 调用方法:");
    let rect = Rectangle {
        width: 30,
        height: 50,
    };
    println!("   矩形: {:?}", rect);
    println!("   面积: {}", rect.area());
    println!("   周长: {}", rect.perimeter());
    println!("   宽度是否大于0: {}", rect.width());

    // 8. 调用关联函数
    println!("\n8. 调用关联函数:");
    let rect2 = Rectangle::new(20, 40);
    let square = Rectangle::square(25);
    println!("   新矩形: {:?}", rect2);
    println!("   正方形: {:?}", square);

    // 9. 方法调用链
    println!("\n9. 比较矩形:");
    println!("   rect 能容纳 rect2 吗? {}", rect.can_hold(&rect2));
    println!("   rect 能容纳 square 吗? {}", rect.can_hold(&square));

    // 10. 可变方法
    println!("\n10. 可变方法:");
    let mut rect3 = Rectangle::new(10, 20);
    println!("   缩放前: {:?}, 面积: {}", rect3, rect3.area());
    rect3.scale(2);
    println!("   缩放后: {:?}, 面积: {}", rect3, rect3.area());

    // 11. 消耗 self 的方法
    println!("\n11. 消耗 self 的方法:");
    let rect4 = Rectangle::new(30, 50);
    let new_square = rect4.into_square();
    println!("   转换为正方形: {:?}", new_square);
    // println!("{:?}", rect4); // 错误！rect4 已被消耗

    // 12. 包含引用的结构体
    println!("\n12. 包含引用的结构体:");
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("Could not find a '.'");
    let excerpt = ImportantExcerpt {
        part: first_sentence,
    };
    println!("   摘录: {:?}", excerpt);

    // 13. 使用 Debug trait
    println!("\n13. 使用 Debug trait:");
    println!("   rect = {:?}", rect);
    println!("   rect = {:#?}", rect); // 美化输出

    // 14. 解构结构体
    println!("\n14. 解构结构体:");
    let Rectangle { width, height } = rect;
    println!("   宽度: {}, 高度: {}", width, height);

    // 15. 嵌套结构体
    println!("\n15. 嵌套结构体:");
    let person = Person {
        name: String::from("Alice"),
        age: 30,
        address: Address {
            street: String::from("123 Main St"),
            city: String::from("Wonderland"),
            zipcode: String::from("12345"),
        },
    };
    println!("   {:#?}", person);
}

// 创建用户的函数
fn build_user(email: String, username: String) -> User {
    User {
        email,    // 字段初始化简写
        username, // 字段初始化简写
        active: true,
        sign_in_count: 1,
    }
}

// 嵌套结构体示例
#[derive(Debug)]
struct Address {
    street: String,
    city: String,
    zipcode: String,
}

#[derive(Debug)]
struct Person {
    name: String,
    age: u32,
    address: Address,
}
