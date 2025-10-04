use anchor_lang::prelude::*;

declare_id!("EeGxDvPChS6X6pgSTCZ1BVHoFA1t8DS1WLU9Y7Znoz4a");

#[program]
pub mod my_first_project {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
