use anchor_lang::prelude::*;

declare_id!("3xCAj465K2e3km7fxLnEctBtwkQf11PBM2kYAQfbrFuZ");

#[program]
pub mod my_project {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
