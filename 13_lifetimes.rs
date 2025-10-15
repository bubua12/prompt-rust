// ============================================
// 13. Rust 生命周期 (Lifetimes)
// ============================================

use std::fmt::Display;

fn main() {
    println!("=== Rust 生命周期学习 ===\n");

    // ========== 生命周期基础 ==========
    
    println!("1. 为什么需要生命周期:");
    println!("   生命周期是 Rust 用来防止悬垂引用的机制");
    
    // 以下代码无法编译（悬垂引用）
    // {
    //     let r;
    //     {
    //         let x = 5;
    //         r = &x;
    //     } // x 在这里离开作用域
    //     println!("r: {}", r); // 错误！x 已经被释放
    // }

    // 2. 函数中的生命周期
    println!("\n2. 函数中的生命周期:");
    let string1 = String::from("abcd");
    let string2 = "xyz";
    
    let result = longest(string1.as_str(), string2);
    println!("   最长的字符串是: {}", result);

    // 3. 生命周期和作用域
    println!("\n3. 生命周期和作用域:");
    let string1 = String::from("long string is long");
    {
        let string2 = String::from("xyz");
        let result = longest(string1.as_str(), string2.as_str());
        println!("   最长的字符串是: {}", result);
    }
    // result 在这里已经无效，因为 string2 已被释放

    // 4. 生命周期注解语法
    println!("\n4. 生命周期注解语法:");
    println!("   &i32        // 引用");
    println!("   &'a i32     // 带有显式生命周期的引用");
    println!("   &'a mut i32 // 带有显式生命周期的可变引用");

    // ========== 结构体中的生命周期 ==========
    
    println!("\n5. 结构体中的生命周期:");
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("Could not find a '.'");
    let excerpt = ImportantExcerpt {
        part: first_sentence,
    };
    println!("   摘录: {}", excerpt.part);

    // 6. 生命周期省略规则
    println!("\n6. 生命周期省略规则:");
    println!("   规则1: 每个引用参数都有自己的生命周期");
    println!("   规则2: 如果只有一个输入生命周期参数，那么它被赋给所有输出生命周期参数");
    println!("   规则3: 如果有多个输入生命周期参数，但其中一个是 &self 或 &mut self，");
    println!("         那么 self 的生命周期被赋给所有输出生命周期参数");

    // 示例
    let s = String::from("hello");
    let first = first_word(&s);
    println!("   第一个单词: {}", first);

    // ========== 方法定义中的生命周期 ==========
    
    println!("\n7. 方法定义中的生命周期:");
    let excerpt = ImportantExcerpt {
        part: "Once upon a time",
    };
    println!("   层级: {}", excerpt.level());
    
    let announcement = String::from("Attention please");
    excerpt.announce_and_return_part(&announcement);

    // ========== 静态生命周期 ==========
    
    println!("\n8. 静态生命周期:");
    let s: &'static str = "我有静态生命周期";
    println!("   {}", s);
    println!("   字符串字面值都有 'static 生命周期");

    // ========== 泛型、Trait Bounds 和生命周期 ==========
    
    println!("\n9. 泛型、Trait Bounds 和生命周期结合:");
    let string1 = String::from("abcd");
    let string2 = "xyz";
    let result = longest_with_an_announcement(
        string1.as_str(),
        string2,
        "今天是特别的一天",
    );
    println!("   最长的字符串是: {}", result);

    // ========== 多个生命周期参数 ==========
    
    println!("\n10. 多个生命周期参数:");
    let string1 = String::from("abcd");
    let string2 = "efghij";
    let result = longest_with_prefix(&string1, string2, "前缀: ");
    println!("   {}", result);

    // ========== 生命周期子类型 ==========
    
    println!("\n11. 生命周期子类型:");
    let string1 = String::from("long string");
    let string2 = String::from("short");
    
    let parser = Parser {
        data: &string1,
    };
    println!("   解析器数据: {}", parser.parse());

    // ========== 复杂的生命周期示例 ==========
    
    println!("\n12. 复杂的生命周期示例:");
    let mut context = Context {
        data: &String::from("context data"),
    };
    let s = String::from("some data");
    context.set_data(&s);
    println!("   上下文数据: {}", context.get_data());

    // 13. 生命周期和闭包
    println!("\n13. 生命周期和闭包:");
    let data = String::from("closure data");
    let closure = || {
        println!("   闭包捕获的数据: {}", data);
    };
    closure();

    // 14. 生命周期和 Box
    println!("\n14. 生命周期和 Box:");
    let boxed = BoxedData::new("boxed data");
    println!("   装箱的数据: {}", boxed.get());

    // ========== 实际应用示例 ==========
    
    println!("\n15. 实际应用 - 配置管理:");
    let config_str = String::from("debug=true,timeout=30");
    let config = Config::parse(&config_str);
    println!("   配置: {}", config.raw);

    println!("\n16. 实际应用 - 缓存:");
    let value = String::from("cached value");
    let cache = Cache::new(&value);
    println!("   缓存的值: {}", cache.get());

    // 17. 生命周期边界
    println!("\n17. 生命周期边界:");
    let ref_holder = RefHolder {
        reference: &String::from("reference"),
    };
    ref_holder.print();

    println!("\n生命周期学习完成！");
}

// ========== 基本生命周期标注 ==========

// 没有生命周期标注会导致编译错误
// fn longest(x: &str, y: &str) -> &str { // 错误！
//     if x.len() > y.len() {
//         x
//     } else {
//         y
//     }
// }

// 正确的写法：添加生命周期标注
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// ========== 结构体定义中的生命周期 ==========

struct ImportantExcerpt<'a> {
    part: &'a str,
}

// 方法定义中的生命周期
impl<'a> ImportantExcerpt<'a> {
    // 生命周期省略规则适用
    fn level(&self) -> i32 {
        3
    }

    // 多个生命周期
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("   请注意: {}", announcement);
        self.part
    }
}

// ========== 生命周期省略示例 ==========

// 编译器可以推断生命周期（省略规则2）
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

// 完整写法
#[allow(dead_code)]
fn first_word_explicit<'a>(s: &'a str) -> &'a str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

// ========== 泛型、Trait 和生命周期结合 ==========

fn longest_with_an_announcement<'a, T>(
    x: &'a str,
    y: &'a str,
    ann: T,
) -> &'a str
where
    T: Display,
{
    println!("   公告! {}", ann);
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// ========== 多个生命周期参数 ==========

fn longest_with_prefix<'a, 'b>(
    x: &'a str,
    y: &'a str,
    prefix: &'b str,
) -> String {
    format!("{}{}", prefix, if x.len() > y.len() { x } else { y })
}

// ========== 生命周期子类型 ==========

struct Parser<'a> {
    data: &'a str,
}

impl<'a> Parser<'a> {
    fn parse(&self) -> &str {
        self.data
    }
}

// ========== 复杂的生命周期示例 ==========

struct Context<'a> {
    data: &'a String,
}

impl<'a> Context<'a> {
    fn get_data(&self) -> &str {
        self.data
    }

    fn set_data(&mut self, data: &'a String) {
        self.data = data;
    }
}

// ========== 生命周期和 Box ==========

struct BoxedData<'a> {
    data: Box<&'a str>,
}

impl<'a> BoxedData<'a> {
    fn new(s: &'a str) -> Self {
        BoxedData {
            data: Box::new(s),
        }
    }

    fn get(&self) -> &str {
        *self.data
    }
}

// ========== 实际应用示例 ==========

// 配置管理
struct Config<'a> {
    raw: &'a str,
}

impl<'a> Config<'a> {
    fn parse(s: &'a str) -> Self {
        Config { raw: s }
    }
}

// 缓存
struct Cache<'a, T> {
    value: &'a T,
}

impl<'a, T> Cache<'a, T> {
    fn new(value: &'a T) -> Self {
        Cache { value }
    }

    fn get(&self) -> &T {
        self.value
    }
}

// 生命周期边界
struct RefHolder<'a> {
    reference: &'a String,
}

impl<'a> RefHolder<'a> {
    fn print(&self) {
        println!("   持有的引用: {}", self.reference);
    }
}

// ========== 高级生命周期示例 ==========

// 返回引用的函数
#[allow(dead_code)]
fn choose_str<'a>(first: &'a str, _second: &str, choice: bool) -> &'a str {
    if choice {
        first
    } else {
        // second // 错误！second 没有 'a 生命周期
        first
    }
}

// 生命周期约束
#[allow(dead_code)]
fn print_ref<'a, T>(t: &'a T)
where
    T: Display + 'a,
{
    println!("{}", t);
}

// 'static 约束
#[allow(dead_code)]
fn get_static() -> &'static str {
    "I have a static lifetime"
}

// ========== Trait 对象的生命周期 ==========

trait Drawable {
    fn draw(&self);
}

struct Screen<'a> {
    components: Vec<&'a dyn Drawable>,
}

// ========== 生命周期和智能指针 ==========

use std::rc::Rc;

#[allow(dead_code)]
struct SharedData<'a> {
    data: Rc<&'a str>,
}

// ========== 总结 ==========

/*
生命周期规则总结:

1. 每个引用都有一个生命周期
2. 生命周期参数用于描述引用之间的关系
3. 生命周期省略规则:
   - 每个引用参数都有自己的生命周期
   - 如果只有一个输入生命周期，它被赋给所有输出生命周期
   - 如果有 &self 或 &mut self，self 的生命周期被赋给所有输出

4. 'static 生命周期:
   - 表示引用在整个程序期间都有效
   - 所有字符串字面值都有 'static 生命周期

5. 生命周期标注不改变任何引用的生命周期长短
6. 生命周期标注只是告诉编译器如何检查引用的有效性
*/
