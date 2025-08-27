use anchor_lang::prelude::*;

// 导入d1模块的类型定义
pub mod d1;
use d1::*;

declare_id!("7qyGgxtcFJjEAg8S9YcnV7jfgjnyyBwsaSpz6iNdmy5h");

#[program]
pub mod my_solana_app {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count = 0;
        msg!("Counter initialized with count: {}", counter.count);
        Ok(())
    }

    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.count = counter.count.checked_add(1).unwrap();
        msg!("Counter incremented to: {}", counter.count);
        Ok(())
    }
}
