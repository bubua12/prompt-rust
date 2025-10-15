// ============================================
// Rust 学习教程 - README
// ============================================

/*
欢迎来到 Rust 学习之旅！

本项目包含了 13 个详细的 Rust 教程文件，涵盖了从基础到高级的所有重要概念。
每个文件都是一个独立的、可运行的程序，包含大量注释和示例。

## 文件列表：

01_variables.rs              - 变量、可变性、常量、变量遮蔽
02_data_types.rs             - 数据类型（标量、复合、字符串等）
03_functions.rs              - 函数、参数、返回值、闭包
04_control_flow.rs           - 流程控制（if、loop、while、for、match）
05_ownership.rs              - 所有权、借用、引用、切片
06_structs.rs                - 结构体、方法、关联函数
07_enums_pattern_matching.rs - 枚举、模式匹配、Option、Result
08_collections.rs            - Vec、String、HashMap 等集合
09_modules.rs                - 包、模块、use、路径
10_error_handling.rs         - panic!、Result、错误传播
11_generics.rs               - 泛型类型、函数、结构体
12_traits.rs                 - Trait 定义、实现、Trait Bounds
13_lifetimes.rs              - 生命周期、引用有效性

## 如何使用：

### 方法 1: 逐个运行文件
```bash
# 编译并运行某个文件
rustc 01_variables.rs
./01_variables  # Windows 上是 01_variables.exe

# 或者使用 rustc 直接运行
rustc 01_variables.rs && ./01_variables
```

### 方法 2: 创建 Cargo 项目（推荐）
```bash
# 创建新项目
cargo new rust_learning
cd rust_learning

# 将学习文件复制到 examples 目录
mkdir examples
cp *.rs examples/

# 运行某个示例
cargo run --example 01_variables
cargo run --example 02_data_types
# ... 等等
```

### 方法 3: 创建 src/bin 目录
```bash
# 在现有项目中
mkdir -p src/bin
cp *.rs src/bin/

# 运行
cargo run --bin 01_variables
cargo run --bin 02_data_types
```

## 学习建议：

1. **按顺序学习**: 建议按照文件编号顺序学习，因为后面的概念会依赖前面的知识。

2. **动手实践**: 不要只是阅读代码，尝试：
   - 运行每个文件
   - 修改代码看看会发生什么
   - 取消注释那些会导致错误的代码，理解为什么会错
   - 尝试添加自己的示例

3. **理解错误**: Rust 编译器的错误信息非常详细和有帮助：
   - 仔细阅读错误信息
   - 理解为什么会出错
   - 学习如何修复

4. **重点概念**:
   - 所有权系统（05_ownership.rs）是 Rust 最独特的特性
   - 生命周期（13_lifetimes.rs）可能需要多次学习才能完全理解
   - Trait（12_traits.rs）是 Rust 多态性的核心

5. **参考资源**:
   - Rust 官方书籍: https://doc.rust-lang.org/book/
   - Rust by Example: https://doc.rust-lang.org/rust-by-example/
   - Rust 标准库文档: https://doc.rust-lang.org/std/

## 知识点概览：

### 基础部分 (01-04)
- 变量和数据类型
- 函数和控制流
- Rust 的基本语法

### 核心概念 (05-07)
- **所有权系统** - Rust 的核心特性
- 结构体和枚举 - 数据组织
- 模式匹配 - 强大的控制流工具

### 数据结构 (08)
- 动态数组、字符串、哈希表
- 常用集合类型的操作

### 代码组织 (09)
- 模块系统
- 代码的可见性和组织

### 错误处理 (10)
- 可恢复和不可恢复的错误
- Result 和 Option 的使用

### 高级特性 (11-13)
- **泛型** - 代码复用
- **Trait** - 定义共享行为
- **生命周期** - 引用有效性

## 常见问题：

Q: 我应该花多长时间学习这些内容？
A: 建议每天学习 1-2 个文件，理解并实践其中的概念。整个学习过程可能需要 1-2 周。

Q: 遇到不懂的概念怎么办？
A: 1) 先尝试运行代码，观察输出
   2) 阅读代码注释
   3) 查阅 Rust 官方文档
   4) 在社区（如 Rust 官方论坛）提问

Q: 需要什么基础知识？
A: 有编程经验最好，但不是必需。如果你了解 C、C++ 或其他系统编程语言会更容易理解。

## 下一步：

学完这些基础后，可以：
1. 阅读《The Rust Programming Language》（官方书籍）
2. 尝试小项目：命令行工具、Web 服务器等
3. 学习 async/await 异步编程
4. 探索 Rust 生态系统中的流行库
5. 参与开源项目

## 练习建议：

1. **猜数字游戏**: 使用随机数、用户输入、错误处理
2. **文本分析器**: 读取文件、统计词频、使用 HashMap
3. **简单 Web 服务器**: 使用 actix-web 或 rocket
4. **命令行工具**: 使用 clap 解析参数

祝你学习愉快！🦀

记住：Rust 的学习曲线可能有点陡峭，但一旦掌握，你会发现它是一门非常强大和优雅的语言！
*/

fn main() {
    println!("=== Rust 学习教程 ===\n");
    println!("欢迎来到 Rust 学习之旅！\n");
    println!("本项目包含 13 个详细的教程文件：\n");
    
    let tutorials = vec![
        ("01_variables.rs", "变量、可变性、常量"),
        ("02_data_types.rs", "数据类型"),
        ("03_functions.rs", "函数和闭包"),
        ("04_control_flow.rs", "流程控制"),
        ("05_ownership.rs", "所有权系统"),
        ("06_structs.rs", "结构体"),
        ("07_enums_pattern_matching.rs", "枚举和模式匹配"),
        ("08_collections.rs", "集合类型"),
        ("09_modules.rs", "模块系统"),
        ("10_error_handling.rs", "错误处理"),
        ("11_generics.rs", "泛型"),
        ("12_traits.rs", "Trait"),
        ("13_lifetimes.rs", "生命周期"),
    ];

    for (i, (file, desc)) in tutorials.iter().enumerate() {
        println!("{}. {} - {}", i + 1, file, desc);
    }

    println!("\n运行方法:");
    println!("  rustc <文件名>.rs");
    println!("  ./<文件名>  (Windows: <文件名>.exe)\n");
    
    println!("或使用 Cargo:");
    println!("  cargo run --example <文件名不含.rs>\n");
    
    println!("建议按顺序学习，从 01 开始！");
    println!("\n开始你的 Rust 学习之旅吧！🦀");
}
