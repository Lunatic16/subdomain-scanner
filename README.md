# Subdomain Scanner

A fast and efficient Rust application for scanning subdomains of a given domain using a wordlist.

## Features

- Concurrent DNS resolution for fast scanning
- Optimized wordlist reading using memory mapping for improved performance
- Configurable wordlist file
- Adjustable concurrency level
- Progress bar to track scan progress
- Configurable timeout for DNS queries

## Dependencies

This project requires Rust and Cargo to be installed. Dependencies are managed through Cargo.toml.

## Installation

1. Clone or download this repository
2. Navigate to the project directory
3. Build the application:

```bash
cargo build --release
```

## Usage

```bash
# Basic usage
cargo run -- -d example.com

# With custom wordlist
cargo run -- -d example.com -w /path/to/wordlist.txt

# With custom concurrency (default is 10)
cargo run -- -d example.com -w wordlist.txt -c 20

# With custom timeout (default is 5 seconds)
cargo run -- -d example.com -w wordlist.txt -t 10
```

### Options

- `-d, --domain`: Target domain to scan for subdomains
- `-w, --wordlist`: Path to wordlist file (default: "wordlist.txt")
- `-c, --concurrency`: Number of concurrent requests (default: 10)
- `-t, --timeout`: Timeout for each DNS query in seconds (default: 5)

### Concurrency Recommendations

The optimal concurrency level depends on your network conditions and target:

- **Conservative (1-5)**: For limited bandwidth or when scanning sensitive targets
- **Moderate (10-25)**: Good balance for most scenarios and standard home connections
- **Aggressive (30-50)**: For fast connections and non-sensitive targets
- **High (50+)**: For enterprise-grade connections (may trigger rate limiting)

**Default recommendation**: Start with 10-25 concurrent requests for most use cases.

## Wordlist Format

The wordlist file should contain one subdomain per line. Example:

```
www
mail
ftp
admin
test
```

## Example

```bash
cargo run -- -d google.com -w wordlist.txt -c 15
```

This will scan google.com for subdomains using the wordlist.txt file with 15 concurrent requests.

## Performance Optimizations

The application uses memory mapping (mmap) to efficiently read large wordlist files, which significantly improves performance compared to traditional file I/O methods. This approach:

- Reduces memory usage by mapping the file directly to memory
- Improves read performance for large files
- Allows the OS to handle caching efficiently

## Best Practices and Considerations

### DNS Rate Limiting
- Most DNS servers implement rate limiting to prevent abuse
- High concurrency may result in temporary blocks from DNS providers
- Start with lower concurrency and increase gradually if needed

### Network Considerations
- Higher concurrency uses more network bandwidth
- Consider your internet connection capacity
- Corporate networks may have additional restrictions

### Ethical Usage
- Always obtain proper authorization before scanning domains you don't own
- Respect rate limits and don't overwhelm target servers
- Be aware of local laws and regulations regarding network scanning

## License

This project is licensed under the MIT License.