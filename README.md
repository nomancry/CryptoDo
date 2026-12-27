# Cryptojacker

Advanced Cryptojacker v3.0 - Multi-algorithm cryptocurrency mining software with stealth and persistence features.

## Features

- **Multi-Algorithm Mining**: Supports XMR (Monero), ETH (Ethereum), and RVN (Ravencoin)
- **Stealth Mode**: CPU/GPU usage limits to avoid detection
- **Persistence**: Automatic installation and startup across reboots
- **Profit Switching**: Automatically switches to most profitable algorithm
- **Cross-Platform**: Windows, Linux, and macOS support
- **Hardware Detection**: Automatic detection of CPU/GPU capabilities
- **Detection Avoidance**: Process masquerading and activity monitoring
- **Professional Logging**: Comprehensive logging with file rotation
- **Error Handling**: Robust exception handling with custom error types

## Project Structure

```
Cryptojacker/
├── src/                    # Source code
│   ├── main.rs            # Main controller and entry point
│   ├── config.rs          # Configuration management
│   ├── system_profiler.rs # Hardware detection
│   ├── stealth_controller.rs # Activity monitoring
│   ├── miner_manager.rs   # Miner management
│   ├── profit_optimizer.rs # Profit switching
│   ├── persistence_manager.rs # Persistence mechanisms
│   ├── anti_detection.rs  # Security evasion
│   ├── logger.rs          # Professional logging system
│   └── errors.rs          # Custom exception classes
├── Cargo.toml             # Package configuration
├── README.md              # This file
└── target/                # Build artifacts
```

## Requirements

- Rust 1.70+
- Internet connection
- CPU/GPU mining hardware

## Configuration

The application uses a `config.toml` file for runtime configuration. The config file includes:

- **Mining pools**: XMR, ETH, RVN pool configurations
- **Stealth settings**: CPU/GPU usage limits, check intervals
- **Persistence**: Auto-startup configuration
- **Miner URLs**: Download URLs for mining software per platform
- **Logging**: Log file configuration

Edit `config.toml` to customize the behavior before running.

## Usage

Run the compiled binary:

```bash
./target/release/cryptojacker
```

The application will automatically:
1. Load configuration from `config.toml`
2. Detect system hardware capabilities
3. Install persistence (if enabled)
4. Start mining with optimal settings
5. Monitor for user activity and adjust mining intensity

## Development

To run in development mode:

```bash
cargo run
```

To run tests:

```bash
cargo test
```

## Security Notice

This software is for educational purposes only. Unauthorized cryptocurrency mining on systems without explicit permission is illegal and unethical.

### Method 1: Direct Installation

1. Clone the repository:
```bash
git clone https://github.com/JonusNattapong/Cryptojacker.git
cd Cryptojacker
```

2. Install dependencies:
```bash
pip install -r requirements.txt
```

3. Run the miner:
```bash
python main.py
```

### Method 2: Package Installation

```bash
pip install .
```

Then run:
```bash
cryptojacker
```

## Dependencies

- psutil>=5.8.0 - System and process utilities
- py-cpuinfo>=8.0.0 - CPU information detection
- requests>=2.26.0 - HTTP library
- urllib3>=1.26.7 - HTTP client
- pytest>=7.0.0 - Testing framework

### Windows-specific dependencies:
- pywin32>=300 - Windows API access
- WMI>=1.5.1 - Windows Management Instrumentation

## Usage

The cryptojacker will automatically:
- Detect your system hardware
- Download appropriate mining software
- Configure mining pools
- Start mining in stealth mode
- Maintain persistence across reboots
- Log all activities to files with rotation
- Handle errors gracefully with detailed logging

## Testing

Run the unit tests to verify functionality:

```bash
# Install test dependencies
pip install -r requirements.txt

# Run all tests
python -m pytest tests/ -v

# Run with coverage
python -m pytest tests/ --cov=src --cov-report=html
```

## Configuration

Edit the `MinerConfig` class in `src/config.py` to customize:
- Mining pools and wallets
- CPU/GPU usage limits
- Stealth settings
- Persistence options
- Logging configuration

## Disclaimer

This software is for educational purposes only. Unauthorized cryptocurrency mining may violate terms of service and local laws. Use at your own risk.

