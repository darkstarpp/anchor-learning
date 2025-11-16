use anchor_lang::prelude::*;

declare_id!("CsEbRdnejAhbwBgjPZ7Ah7ELnNoDUiEBcFmdsUfkbPBJ");

#[program]
pub mod anchor_learning {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
