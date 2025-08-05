# Backpack SDK for Rust

A Rust SDK for the Backpack Exchange API, providing a high-level interface for trading and market data operations.

## Features

- **Market Data**: Get exchange information, order books, recent trades
- **Trading**: Create and manage orders (market, limit, stop-loss, take-profit)
- **Account Management**: View account information and balances
- **Authentication**: Secure API key authentication
- **Error Handling**: Comprehensive error handling with custom error types
- **Async/Await**: Full async support with Tokio runtime
- **Type Safety**: Strongly typed API with Rust's type system

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
backpack-sdk = "0.1.0"
tokio = { version = "1.0", features = ["full"] }
```

## Quick Start

### Basic Usage

```rust
use backpack_sdk::prelude::*;
use tokio;

#[tokio::main]
async fn main() -> Result<()> {
    // Create a new API client
    let api = BackpackApi::new()?;
    
    // Get server time
    let server_time = api.get_server_time().await?;
    println!("Server time: {}", server_time);
    
    // Get exchange information
    let symbols = api.get_exchange_info().await?;
    println!("Found {} symbols", symbols.len());
    
    // Check if a symbol exists
    let exists = api.symbol_exists("SOL-USDC").await?;
    println!("SOL-USDC exists: {}", exists);
    
    Ok(())
}
```

### Authenticated Usage

```rust
use backpack_sdk::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    // Create an authenticated API client
    let api = BackpackApi::with_auth("your_api_key", "your_api_secret")?;
    
    // Get account information
    let account = api.get_account_info().await?;
    println!("Account ID: {}", account.account_id);
    
    // Get balances
    let balances = api.get_balances().await?;
    for balance in balances {
        println!("{}: {} free, {} locked", 
            balance.asset, balance.free, balance.locked);
    }
    
    // Create a market order
    let order = api.create_market_order(
        "SOL-USDC",
        OrderSide::Buy,
        "1.0"
    ).await?;
    
    println!("Created order: {}", order.id);
    
    Ok(())
}
```

### Configuration

You can customize the API client configuration:

```rust
use backpack_sdk::{BackpackApi, BackpackConfig};

let config = BackpackConfig::new()
    .with_base_url("https://api.backpack.exchange")
    .with_timeout(30)
    .with_max_retries(3);

let api = BackpackApi::with_config(config)?;
```

### Environment Variables

You can also configure the client using environment variables:

```bash
export BACKPACK_API_KEY="your_api_key"
export BACKPACK_API_SECRET="your_api_secret"
export BACKPACK_BASE_URL="https://api.backpack.exchange"
export BACKPACK_TIMEOUT="30"
```

Then create the client:

```rust
let api = BackpackApi::with_config(BackpackConfig::from_env()?)?;
```

## API Reference

### Market Data

- `get_server_time()` - Get server time
- `get_exchange_info()` - Get all exchange symbols
- `get_symbols()` - Get list of all symbols
- `get_symbol_info(symbol)` - Get specific symbol information
- `symbol_exists(symbol)` - Check if symbol exists
- `get_order_book(symbol, limit)` - Get order book for symbol
- `get_recent_trades(symbol, limit)` - Get recent trades for symbol

### Trading (Requires Authentication)

- `create_market_order(symbol, side, quantity)` - Create market order
- `create_limit_order(symbol, side, quantity, price)` - Create limit order
- `cancel_order(symbol, order_id, client_order_id)` - Cancel order
- `get_order_status(symbol, order_id, client_order_id)` - Get order status
- `get_open_orders(symbol)` - Get open orders
- `get_all_open_orders()` - Get all open orders

### Account Management (Requires Authentication)

- `get_account_info()` - Get account information
- `get_balances()` - Get all balances
- `get_balance(asset)` - Get balance for specific asset

## Error Handling

The SDK provides comprehensive error handling:

```rust
use backpack_sdk::error::BackpackError;

match api.get_exchange_info().await {
    Ok(symbols) => {
        // Handle success
        println!("Found {} symbols", symbols.len());
    }
    Err(BackpackError::HttpError(e)) => {
        // Handle HTTP errors
        println!("HTTP error: {}", e);
    }
    Err(BackpackError::AuthError(msg)) => {
        // Handle authentication errors
        println!("Auth error: {}", msg);
    }
    Err(BackpackError::ApiError { message, status_code }) => {
        // Handle API errors
        println!("API error ({}): {}", status_code.unwrap_or(0), message);
    }
    Err(e) => {
        // Handle other errors
        println!("Other error: {}", e);
    }
}
```

## Examples

See the `examples/` directory for more detailed examples:

- `basic_usage.rs` - Basic API usage
- `trading.rs` - Trading operations
- `market_data.rs` - Market data operations

Run examples with:

```bash
cargo run --example basic_usage
```

## Development

### Building

```bash
cargo build
```

### Testing

```bash
cargo test
```

### Running Examples

```bash
cargo run --example basic_usage
```

## License

MIT License - see LICENSE file for details.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Run tests
6. Submit a pull request

## Support

For issues and questions, please open an issue on GitHub.

## Changelog

### 0.1.0
- Initial release
- Basic market data functionality
- Trading operations
- Account management
- Error handling
- Async/await support 