use anyhow::Result;
use clap::Parser;
use futures::stream::{self, StreamExt};
use indicatif::{ProgressBar, ProgressStyle};
use memmap2::Mmap;
use std::fs::OpenOptions;
use std::net::IpAddr;
use std::time::Duration;
use trust_dns_resolver::config::*;
use trust_dns_resolver::TokioAsyncResolver;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Target domain to scan
    #[arg(short, long)]
    domain: String,

    /// Path to wordlist file
    #[arg(short, long, default_value = "wordlist.txt")]
    wordlist: String,

    /// Number of concurrent requests
    #[arg(short, long, default_value_t = 10)]
    concurrency: usize,

    /// Timeout for each DNS query in seconds
    #[arg(short, long, default_value_t = 5)]
    timeout: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    
    println!("Starting subdomain scan for: {}", args.domain);
    println!("Using wordlist: {}", args.wordlist);
    println!("Concurrency: {}", args.concurrency);
    
    // Read wordlist
    let subdomains = read_wordlist(&args.wordlist)?;
    println!("Loaded {} subdomains to check\n", subdomains.len());
    
    // Create DNS resolver
    let resolver = create_resolver()?;
    
    // Create progress bar
    let pb = ProgressBar::new(subdomains.len() as u64);
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})")?
        .progress_chars("#>-"));
    
    // Perform concurrent DNS lookups
    let found_subdomains = stream::iter(subdomains)
        .map(|subdomain| {
            let resolver = resolver.clone();
            let domain = args.domain.clone();
            let pb = pb.clone();
            async move {
                let result = check_subdomain(&resolver, &subdomain, &domain, args.timeout).await;
                pb.inc(1);
                result.map(|_ip| format!("{}.{}", subdomain, domain))
            }
        })
        .buffer_unordered(args.concurrency)
        .filter_map(|result| async { result.ok() })
        .collect::<Vec<_>>()
        .await;
    
    pb.finish_with_message("Scan completed!");
    
    // Print results
    if found_subdomains.is_empty() {
        println!("\nNo subdomains found.");
    } else {
        println!("\nFound {} subdomains:", found_subdomains.len());
        for subdomain in found_subdomains {
            println!("  [+] {}", subdomain);
        }
    }
    
    Ok(())
}

fn read_wordlist(path: &str) -> Result<Vec<String>> {
    // Open the file and create a memory map
    let file = OpenOptions::new().read(true).open(path)?;
    let mmap = unsafe { Mmap::map(&file)? };

    // Convert to string slice
    let content = std::str::from_utf8(&mmap)?;

    let mut subdomains = Vec::new();

    for line in content.lines() {
        let line = line.trim();
        if !line.is_empty() {
            subdomains.push(line.to_string());
        }
    }

    Ok(subdomains)
}

fn create_resolver() -> Result<TokioAsyncResolver> {
    let resolver = TokioAsyncResolver::tokio(
        ResolverConfig::default(),
        ResolverOpts::default(),
    );
    Ok(resolver)
}

async fn check_subdomain(
    resolver: &TokioAsyncResolver,
    subdomain: &str,
    domain: &str,
    timeout: u64,
) -> Result<IpAddr> {
    let full_domain = format!("{}.{}", subdomain, domain);
    
    // Set a timeout for the DNS query
    match tokio::time::timeout(
        Duration::from_secs(timeout),
        resolver.lookup_ip(&full_domain),
    )
    .await
    {
        Ok(Ok(ip_lookup)) => {
            if let Some(ip) = ip_lookup.iter().next() {
                Ok(ip)
            } else {
                anyhow::bail!("No IP found");
            }
        }
        Ok(Err(_)) => anyhow::bail!("DNS lookup failed"),
        Err(_) => anyhow::bail!("Timeout"),
    }
}