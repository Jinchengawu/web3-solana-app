use anchor_lang::prelude::*;

declare_id!("7qyGgxtcFJjEAg8S9YcnV7jfgjnyyBwsaSpz6iNdmy5h");

#[program]
pub mod my_solana_app {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
