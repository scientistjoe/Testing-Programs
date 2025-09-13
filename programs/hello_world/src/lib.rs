use anchor_lang::prelude::*;

declare_id!("BuxWmDNhV3MDctotK4PY8sKCQmGMfu5DsENCHRXFqWV3");

#[program]
pub mod hello_world {
    use super::*;

    pub fn hello_world(ctx: Context<Initialize>) -> Result<()> {
        msg!(hello world, from solana smaert contract);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
