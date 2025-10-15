// ============================================
// 09. Rust 包和模块 (Packages and Modules)
// ============================================

// 模块系统包括：
// - Packages（包）：Cargo 的一个功能，让你构建、测试和分享 crate
// - Crates（单元包）：一个模块的树形结构，它形成了库或二进制项目
// - Modules（模块）和 use：让你控制作用域和路径的私有性
// - Paths（路径）：一个命名例如结构体、函数或模块等项的方式

// ========== 定义模块 ==========

// 1. 基本模块定义
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("   添加到等待列表");
        }

        fn seat_at_table() {
            println!("   在桌子旁就座");
        }
    }

    mod serving {
        fn take_order() {
            println!("   接受订单");
        }

        fn serve_order() {
            println!("   上菜");
        }

        fn take_payment() {
            println!("   收款");
        }
    }
}

// 2. 使用 pub 使模块公开
pub fn eat_at_restaurant() {
    // 绝对路径
    crate::front_of_house::hosting::add_to_waitlist();

    // 相对路径
    front_of_house::hosting::add_to_waitlist();
}

// ========== use 关键字 ==========

// 3. 使用 use 将路径引入作用域
mod customer {
    use crate::front_of_house::hosting;

    pub fn eat_at_restaurant() {
        hosting::add_to_waitlist();
    }
}

// 4. 使用 as 关键字重命名
use std::fmt::Result;
use std::io::Result as IoResult;

// 5. 使用 pub use 重导出名称
pub use crate::front_of_house::hosting;

// 6. 使用嵌套路径清理大量的 use 行
use std::collections::{HashMap, HashSet, BTreeMap};
use std::io::{self, Write};

// ========== 将模块拆分成不同文件 ==========

// 在实际项目中，你会这样组织：
// src/
//   lib.rs 或 main.rs
//   front_of_house.rs
//   front_of_house/
//     hosting.rs
//     serving.rs

// ========== 嵌套模块示例 ==========

mod sound {
    pub mod instrument {
        pub mod woodwind {
            pub fn clarinet() {
                println!("   单簧管");
            }
        }

        pub mod brass {
            pub fn trumpet() {
                println!("   小号");
            }
        }
    }

    pub mod voice {
        pub fn soprano() {
            println!("   女高音");
        }
    }
}

// ========== 相对路径：super ==========

fn serve_order() {
    println!("   上菜");
}

mod back_of_house {
    fn fix_incorrect_order() {
        cook_order();
        super::serve_order(); // 使用 super 访问父模块
    }

    fn cook_order() {
        println!("   做菜");
    }

    // 结构体和枚举的可见性
    pub struct Breakfast {
        pub toast: String,      // 公开字段
        seasonal_fruit: String, // 私有字段
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from("peaches"),
            }
        }
    }

    // 枚举的所有成员都是公开的
    pub enum Appetizer {
        Soup,
        Salad,
    }

    pub fn test_fix_order() {
        fix_incorrect_order();
    }
}

// ========== 使用外部包 ==========

// 在 Cargo.toml 中添加依赖：
// [dependencies]
// rand = "0.8.5"

// 然后可以使用：
// use rand::Rng;

// ========== 模块的私有性规则 ==========

mod privacy {
    // 默认情况下，所有项都是私有的
    fn private_function() {
        println!("   这是私有函数");
    }

    // 使用 pub 使其公开
    pub fn public_function() {
        println!("   这是公开函数");
        private_function(); // 模块内部可以访问私有项
    }

    pub mod public_module {
        pub fn public_nested_function() {
            println!("   公开的嵌套函数");
        }

        fn private_nested_function() {
            println!("   私有的嵌套函数");
        }
    }

    mod private_module {
        pub fn public_function_in_private_module() {
            println!("   私有模块中的公开函数");
        }
    }
}

fn main() {
    println!("=== Rust 包和模块学习 ===\n");

    // 1. 调用模块中的函数
    println!("1. 调用模块中的函数:");
    eat_at_restaurant();

    // 2. 使用 use 引入的路径
    println!("\n2. 使用 use 引入:");
    customer::eat_at_restaurant();

    // 3. 重导出的路径
    println!("\n3. 重导出的路径:");
    hosting::add_to_waitlist();

    // 4. 嵌套模块
    println!("\n4. 嵌套模块:");
    sound::instrument::woodwind::clarinet();
    sound::instrument::brass::trumpet();
    sound::voice::soprano();

    // 5. super 关键字
    println!("\n5. super 关键字:");
    back_of_house::test_fix_order();

    // 6. 结构体的可见性
    println!("\n6. 结构体的可见性:");
    let mut meal = back_of_house::Breakfast::summer("黑麦");
    meal.toast = String::from("小麦");
    println!("   早餐吐司: {}", meal.toast);
    // meal.seasonal_fruit = String::from("blueberries"); // 错误！私有字段

    // 7. 枚举的可见性
    println!("\n7. 枚举的可见性:");
    let order1 = back_of_house::Appetizer::Soup;
    let order2 = back_of_house::Appetizer::Salad;
    println!("   点了 {:?} 和 {:?}", order1, order2);

    // 8. 使用集合（已通过 use 引入）
    println!("\n8. 使用引入的集合:");
    let mut map = HashMap::new();
    map.insert("key", "value");
    println!("   HashMap: {:?}", map);

    let mut set = HashSet::new();
    set.insert(1);
    set.insert(2);
    println!("   HashSet: {:?}", set);

    // 9. 模块的私有性
    println!("\n9. 模块的私有性:");
    privacy::public_function();
    privacy::public_module::public_nested_function();
    // privacy::private_function(); // 错误！私有函数
    // privacy::private_module::public_function_in_private_module(); // 错误！私有模块

    // 10. 路径示例
    println!("\n10. 路径示例:");
    println!("   - 绝对路径：crate::front_of_house::hosting::add_to_waitlist()");
    println!("   - 相对路径：front_of_house::hosting::add_to_waitlist()");
    println!("   - super：super::serve_order()");
    println!("   - self：self::function_name()");
}

// ========== 总结：模块系统规则 ==========

/*
模块系统规则总结：

1. 从 crate 根节点开始
   - 编译 crate 时，编译器首先在 crate 根文件中寻找需要编译的代码
   - 对于库 crate，是 src/lib.rs
   - 对于二进制 crate，是 src/main.rs

2. 声明模块
   - 在 crate 根文件中，你可以声明新模块
   - 例如：mod garden; 编译器会在这些地方查找模块代码：
     * 内联，在 {} 内
     * 在文件 src/garden.rs
     * 在文件 src/garden/mod.rs

3. 声明子模块
   - 除了 crate 根节点，还可以在其他文件中定义子模块
   - 例如在 src/garden.rs 中定义 mod vegetables;
   - 编译器会在父模块命名的目录中查找子模块代码：
     * 内联
     * 在文件 src/garden/vegetables.rs
     * 在文件 src/garden/vegetables/mod.rs

4. 模块中的代码路径
   - 一旦模块是 crate 的一部分，你可以在隐私规则允许的前提下，
     从同一 crate 内的任意地方使用路径引用该模块的代码

5. 私有性规则
   - 模块中的代码默认是私有的
   - 使用 pub 关键字使模块公开

6. use 关键字
   - 使用 use 创建shortcuts来减少长路径的重复
   - 例如：use crate::garden::vegetables::Asparagus;
   - 之后就可以直接使用 Asparagus
*/
