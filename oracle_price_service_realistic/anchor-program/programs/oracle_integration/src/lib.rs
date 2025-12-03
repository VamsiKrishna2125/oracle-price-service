
use anchor_lang::prelude::*;
pub mod instructions;
pub mod state;
use instructions::*;
declare_id!("Fg6PaFpoGXkYsidMpWxqSW...replace_with_real");
#[program]
pub mod oracle_integration {
    use super::*;
    pub fn get_pyth_price(ctx: Context<GetPythPrice>, price_feed: Pubkey) -> Result<state::PriceData> {
        instructions::get_pyth_price(ctx, price_feed)
    }
    pub fn get_switchboard_price(ctx: Context<GetSwitchboardPrice>, aggregator: Pubkey) -> Result<state::PriceData> {
        instructions::get_switchboard_price(ctx, aggregator)
    }
    pub fn validate_price_consensus(ctx: Context<ValidatePrice>, prices: Vec<state::PriceData>) -> Result<u64> {
        instructions::validate_price_consensus(ctx, prices)
    }
}
