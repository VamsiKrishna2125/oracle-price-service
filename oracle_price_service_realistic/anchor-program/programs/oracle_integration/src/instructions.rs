
use anchor_lang::prelude::*;
use crate::state::{PriceData, PriceSource, OracleConfig};
#[derive(Accounts)]
pub struct GetPythPrice<'info> {
    /// CHECK: Price account passed in
    pub pyth_price_account: AccountInfo<'info>,
}
#[derive(Accounts)]
pub struct GetSwitchboardPrice<'info> {
    /// CHECK: Switchboard account passed in
    pub switchboard_account: AccountInfo<'info>,
}
#[derive(Accounts)]
pub struct ValidatePrice<'info> {
    pub oracle_config: Account<'info, OracleConfig>,
}
pub fn get_pyth_price(ctx: Context<GetPythPrice>, _price_feed: Pubkey) -> Result<PriceData> {
    Ok(PriceData {
        price: 0,
        confidence: 0,
        expo: 0,
        timestamp: Clock::get()?.unix_timestamp,
        source: PriceSource::Pyth,
    })
}
pub fn get_switchboard_price(ctx: Context<GetSwitchboardPrice>, _aggregator: Pubkey) -> Result<PriceData> {
    Ok(PriceData {
        price: 0,
        confidence: 0,
        expo: 0,
        timestamp: Clock::get()?.unix_timestamp,
        source: PriceSource::Switchboard,
    })
}
pub fn validate_price_consensus(ctx: Context<ValidatePrice>, prices: Vec<PriceData>) -> Result<u64> {
    let cfg = &ctx.accounts.oracle_config;
    if prices.is_empty() { return err!(ErrorCode::NoPricesProvided); }
    let mut vals: Vec<i128> = prices.iter().map(|p| p.price as i128).collect();
    vals.sort();
    let median = vals[vals.len()/2] as i64;
    let now = Clock::get()?.unix_timestamp;
    for p in prices.iter() {
        let age = now - p.timestamp;
        if age > cfg.max_staleness { return err!(ErrorCode::PriceStale); }
        if p.confidence > cfg.max_confidence { return err!(ErrorCode::LowConfidence); }
        let diff = ((p.price - median).abs() as u128) * 10_000u128 / (median.abs() as u128 + 1);
        if diff as u64 > cfg.max_deviation { return err!(ErrorCode::PriceDeviationTooLarge); }
    }
    Ok(median as u64)
}
#[error_code]
pub enum ErrorCode {
    #[msg("No prices provided")]
    NoPricesProvided,
    #[msg("Price data stale")]
    PriceStale,
    #[msg("Confidence too high (low confidence)")]
    LowConfidence,
    #[msg("Price deviation too large")]
    PriceDeviationTooLarge,
}
