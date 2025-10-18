// 引入一个外部库，用于测试Cargo的依赖管理和C链接器
use ring::rand::{SecureRandom, SystemRandom};
use std::io::Write;

// --- 健康检查脚本 ---
// 这个程序将测试您的Firebase Studio Rust环境的几个核心功能。

fn main() {
    println!("--- Firebase Studio Rust Environment Health Check ---");

    // 1. 依赖和链接器测试
    // 如果这部分代码能成功编译和运行，说明Cargo和C链接器(stdenv.cc)都工作正常。
    println!(
        "
[1/3] Testing Dependencies (ring crate) & C Linker..."
    );
    let mut random_byte = [0u8; 1];
    let rng = SystemRandom::new();
    match rng.fill(&mut random_byte) {
        Ok(_) => println!(
            "✅ Success: Successfully generated a random byte: {}",
            random_byte[0]
        ),
        Err(_) => println!("❌ Error: Could not generate a random byte."),
    }

    // 2. 调试器测试
    // 我们将在这里设置一个断点，来验证vscode-lldb调试器是否工作。
    println!(
        "
[2/3] Testing Debugger (vscode-lldb)..."
    );
    let mut sum = 0;
    for i in 1..=5 {
        sum += i;
        // 在下面的println!行设置断点，您应该能看到每次循环时`i`和`sum`的值。
        println!("   -> Loop {}: current sum is {}", i, sum);
        // 在调试器模式下强制刷新输出缓冲区
        std::io::stdout().flush().unwrap();
    }
    println!("✅ Success: Loop finished. Final sum is {}", sum);

    // 3. 代码格式化测试 (rustfmt)
    // 下面这行代码的格式是故意写错的，以便测试`cargo fmt`命令。
    let unformatted_variable = true;
    if unformatted_variable {
        println!(
            "
[3/3] Testing Formatter (rustfmt)..."
        );
        println!(
            "✅ Success: If you ran 'cargo fmt', the code for this section should now look clean."
        );
    }

    println!(
        "
--- Health Check Complete ---"
    );
}
