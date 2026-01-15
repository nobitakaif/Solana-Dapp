use anchor_lang::prelude::*;

declare_id!("7d2EaKscom65rA9P2QMTwDeCC1AqnZqetUj3oet3ZFnK");

#[program]
pub mod contract {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
