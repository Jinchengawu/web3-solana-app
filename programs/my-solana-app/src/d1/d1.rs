/*
使用 Anchor 编写一个简单的计数器程序，包含两个指令：

initialize(ctx) ：用 seed 派生出账户，初始化 count = 0
increment(ctx) ：将账户中的 count 加 1

✅ 实现完成！功能已在 lib.rs 中实现：

1. 定义了 Counter 账户结构体，包含 count: u64 字段
2. initialize 指令：
   - 使用 seeds = [b"counter"] 和 bump 派生 PDA 账户
   - 初始化 count = 0
   - 需要 user (payer), counter, system_program 账户

3. increment 指令：
   - 访问同一个 PDA 账户 (使用相同的 seeds)
   - 使用 checked_add(1) 安全地将 count 加 1
   - 防止整数溢出

主要特性：
- 使用 PDA (Program Derived Address) 确保账户唯一性
- 安全的整数运算避免溢出
- 完整的错误处理和日志输出
*/

// 这是d1模块的实现代码，实际的程序逻辑在 ../lib.rs 中
// 这个文件仅作为学习和参考用途

use anchor_lang::prelude::*;

// 注意：这里不要重复定义program模块，应该作为lib.rs的子模块
// 或者单独的练习文件

// =============== 以下是计数器程序的完整实现 ===============

// #[program]
// pub mod counter_program {
//     use super::*;
//
//     pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
//         let counter = &mut ctx.accounts.counter;
//         counter.count = 0;
//         msg!("Counter initialized with count: {}", counter.count);
//         Ok(())
//     }
//
//     pub fn increment(ctx: Context<Increment>) -> Result<()> {
//         let counter = &mut ctx.accounts.counter;
//         counter.count = counter.count.checked_add(1).unwrap();
//         msg!("Counter incremented to: {}", counter.count);
//         Ok(())
//     }
// }

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = user,
        space = 8 + Counter::INIT_SPACE,
        seeds = [b"counter"],
        bump
    )]
    pub counter: Account<'info, Counter>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Increment<'info> {
    #[account(
        mut,
        seeds = [b"counter"],
        bump
    )]
    pub counter: Account<'info, Counter>,
}

#[account]
#[derive(InitSpace)]
pub struct Counter {
    pub count: u64,
}
