// ============================================
// 12. Rust Trait (特征)
// ============================================

use std::fmt;

fn main() {
    println!("=== Rust Trait 学习 ===\n");

    // ========== 定义和实现 Trait ==========
    
    println!("1. 定义和实现 Trait:");
    let article = NewsArticle {
        headline: String::from("企鹅队赢得斯坦利杯冠军!"),
        location: String::from("美国，宾夕法尼亚州，匹兹堡"),
        author: String::from("Iceburgh"),
        content: String::from("匹兹堡企鹅队再次成为 NHL 最好的球队。"),
    };
    println!("   {}", article.summarize());

    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("当然，正如你们都知道的，人们"),
        reply: false,
        retweet: false,
    };
    println!("   {}", tweet.summarize());

    // 2. 默认实现
    println!("\n2. Trait 默认实现:");
    println!("   文章: {}", article.default_summary());
    println!("   推文: {}", tweet.default_summary());

    // 3. Trait 作为参数
    println!("\n3. Trait 作为参数:");
    notify(&article);
    notify(&tweet);

    // 4. Trait Bound 语法
    println!("\n4. Trait Bound 语法:");
    notify_bound(&article);

    // 5. 多个 Trait Bounds
    println!("\n5. 多个 Trait Bounds:");
    notify_multiple(&article);

    // 6. where 子句
    println!("\n6. where 子句简化复杂约束:");
    some_function(&article, &tweet);

    // 7. 返回实现了 Trait 的类型
    println!("\n7. 返回实现了 Trait 的类型:");
    let summary = returns_summarizable();
    println!("   {}", summary.summarize());

    // ========== 标准库中的 Trait ==========
    
    println!("\n8. Display Trait:");
    let point = Point { x: 10, y: 20 };
    println!("   {}", point);

    println!("\n9. Debug Trait:");
    let person = Person {
        name: String::from("Alice"),
        age: 30,
    };
    println!("   {:?}", person);
    println!("   {:#?}", person);

    // 10. Clone 和 Copy Traits
    println!("\n10. Clone Trait:");
    let person2 = person.clone();
    println!("   克隆: {:?}", person2);

    // 11. PartialEq 和 Eq
    println!("\n11. PartialEq Trait:");
    let p1 = Point { x: 1, y: 2 };
    let p2 = Point { x: 1, y: 2 };
    let p3 = Point { x: 3, y: 4 };
    println!("   p1 == p2: {}", p1 == p2);
    println!("   p1 == p3: {}", p1 == p3);

    // 12. PartialOrd 和 Ord
    println!("\n12. PartialOrd Trait:");
    println!("   p1 < p3: {}", p1 < p3);

    // ========== 运算符重载 ==========
    
    println!("\n13. 运算符重载 (Add Trait):");
    let p1 = Point { x: 1, y: 2 };
    let p2 = Point { x: 3, y: 4 };
    let p3 = p1 + p2;
    println!("   Point(1,2) + Point(3,4) = {}", p3);

    // ========== 关联类型 ==========
    
    println!("\n14. 关联类型:");
    let counter = Counter { count: 0 };
    for (i, num) in counter.enumerate() {
        if i >= 5 {
            break;
        }
        println!("   第 {} 项: {}", i + 1, num);
    }

    // ========== 默认泛型类型参数 ==========
    
    println!("\n15. 默认泛型类型参数:");
    let meters = Meters(10);
    let millimeters = Millimeters(100);
    let sum = meters + millimeters;
    println!("   10米 + 100毫米 = {} 毫米", sum.0);

    // ========== 完全限定语法 ==========
    
    println!("\n16. 完全限定语法:");
    let dog = Dog;
    dog.baby_name(); // 方法调用
    Dog::baby_name(); // 关联函数调用
    <Dog as Animal>::baby_name(); // 完全限定语法

    // ========== Supertraits ==========
    
    println!("\n17. Supertraits (父 trait):");
    let point = Point { x: 3, y: 4 };
    point.outline_print();

    // ========== newtype 模式 ==========
    
    println!("\n18. newtype 模式:");
    let w = Wrapper(vec![String::from("hello"), String::from("world")]);
    println!("   包装器: {}", w);

    // ========== 自定义 Traits ==========
    
    println!("\n19. 自定义 Trait:");
    let circle = Circle { radius: 5.0 };
    let rectangle = Rectangle {
        width: 10.0,
        height: 20.0,
    };
    
    println!("   圆形面积: {:.2}", circle.area());
    println!("   圆形周长: {:.2}", circle.perimeter());
    println!("   矩形面积: {:.2}", rectangle.area());
    println!("   矩形周长: {:.2}", rectangle.perimeter());

    // 20. 条件实现
    println!("\n20. 条件实现 (blanket implementations):");
    println!("   标准库中的例子:");
    println!("   impl<T: Display> ToString for T {{ ... }}");
    println!("   任何实现了 Display 的类型都会自动实现 ToString");
    let num = 42;
    let s = num.to_string();
    println!("   42.to_string() = {}", s);
}

// ========== 定义 Trait ==========

pub trait Summary {
    fn summarize(&self) -> String;

    // 默认实现
    fn default_summary(&self) -> String {
        String::from("(阅读更多...)")
    }

    // 默认实现可以调用其他方法
    fn summarize_author(&self) -> String {
        String::from("未知作者")
    }

    fn full_summary(&self) -> String {
        format!("作者: {} - {}", self.summarize_author(), self.summarize())
    }
}

// ========== 为类型实现 Trait ==========

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }

    fn summarize_author(&self) -> String {
        self.author.clone()
    }
}

pub struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }

    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
}

// ========== Trait 作为参数 ==========

// impl Trait 语法
pub fn notify(item: &impl Summary) {
    println!("   突发新闻! {}", item.summarize());
}

// Trait Bound 语法
pub fn notify_bound<T: Summary>(item: &T) {
    println!("   Trait Bound: {}", item.summarize());
}

// 多个 Trait Bounds
pub fn notify_multiple<T: Summary + fmt::Display>(item: &T) {
    println!("   多个 Trait: {}", item.summarize());
}

// where 子句
pub fn some_function<T, U>(_t: &T, _u: &U)
where
    T: Summary + fmt::Display,
    U: Clone + fmt::Debug,
{
    println!("   使用 where 子句简化签名");
}

// ========== 返回实现了 Trait 的类型 ==========

fn returns_summarizable() -> impl Summary {
    Tweet {
        username: String::from("rust_lang"),
        content: String::from("Rust 1.0 发布了!"),
        reply: false,
        retweet: false,
    }
}

// ========== 实现标准 Trait ==========

#[derive(Debug, Clone, PartialEq, PartialOrd)]
struct Person {
    name: String,
    age: u32,
}

// Display Trait
struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// 手动实现 PartialEq
impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

// 手动实现 PartialOrd
impl PartialOrd for Point {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let self_distance = self.x * self.x + self.y * self.y;
        let other_distance = other.x * other.x + other.y * other.y;
        self_distance.partial_cmp(&other_distance)
    }
}

// ========== 运算符重载 ==========

use std::ops::Add;

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

// ========== 关联类型 ==========

pub trait Iterator {
    type Item; // 关联类型

    fn next(&mut self) -> Option<Self::Item>;
}

struct Counter {
    count: u32,
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        self.count += 1;
        if self.count < 6 {
            Some(self.count)
        } else {
            None
        }
    }
}

// ========== 默认泛型类型参数 ==========

#[derive(Debug)]
struct Millimeters(u32);
#[derive(Debug)]
struct Meters(u32);

impl Add<Millimeters> for Meters {
    type Output = Millimeters;

    fn add(self, other: Millimeters) -> Millimeters {
        Millimeters(self.0 * 1000 + other.0)
    }
}

// ========== 完全限定语法 ==========

trait Animal {
    fn baby_name() -> String;
}

struct Dog;

impl Dog {
    fn baby_name() -> String {
        String::from("Spot")
    }
}

impl Animal for Dog {
    fn baby_name() -> String {
        String::from("puppy")
    }
}

impl Dog {
    fn baby_name(&self) {
        println!("   小狗的名字是 Spot");
    }
}

// ========== Supertraits ==========

trait OutlinePrint: fmt::Display {
    fn outline_print(&self) {
        let output = self.to_string();
        let len = output.len();
        println!("   {}", "*".repeat(len + 4));
        println!("   *{}*", " ".repeat(len + 2));
        println!("   * {} *", output);
        println!("   *{}*", " ".repeat(len + 2));
        println!("   {}", "*".repeat(len + 4));
    }
}

impl OutlinePrint for Point {}

// ========== newtype 模式 ==========

struct Wrapper(Vec<String>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

// ========== 自定义几何 Traits ==========

trait Shape {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }

    fn perimeter(&self) -> f64 {
        2.0 * std::f64::consts::PI * self.radius
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }
}
