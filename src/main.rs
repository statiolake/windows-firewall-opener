use clap::Parser;
use std::process::Command;
use tokio::signal;

#[derive(Parser)]
#[command(name = "windows-firewall-opener")]
#[command(about = "Temporarily opens Windows firewall ports")]
struct Args {
    #[arg(short, long, help = "Port number to open")]
    port: u16,
    
    #[arg(short = 'r', long, default_value = "TCP", help = "Protocol (TCP/UDP)")]
    protocol: String,
    
    #[arg(short, long, default_value = "TempPort", help = "Display name for the firewall rule")]
    name: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    
    let rule_name = format!("{}-{}-{}", args.name, args.protocol, args.port);
    
    // Create firewall rule
    let create_result = Command::new("gsudo.exe")
        .args([
            "powershell",
            "-c",
            &format!(
                "New-NetFirewallRule -DisplayName '{}' -Direction Inbound -Protocol {} -LocalPort {} -Action Allow",
                rule_name, args.protocol, args.port
            )
        ])
        .output();
    
    match create_result {
        Ok(output) => {
            if output.status.success() {
                println!("✓ Firewall rule '{}' created successfully", rule_name);
                println!("Port {} ({}) is now open", args.port, args.protocol);
                println!("Press Ctrl+C to remove the rule and exit");
            } else {
                eprintln!("Failed to create firewall rule: {}", String::from_utf8_lossy(&output.stderr));
                return Ok(());
            }
        }
        Err(e) => {
            eprintln!("Failed to execute gsudo: {}", e);
            return Ok(());
        }
    }
    
    // Wait for Ctrl+C
    signal::ctrl_c().await?;
    
    // Remove firewall rule
    println!("\nRemoving firewall rule...");
    let remove_result = Command::new("gsudo.exe")
        .args([
            "powershell",
            "-c",
            &format!("Remove-NetFirewallRule -DisplayName '{}'", rule_name)
        ])
        .output();
    
    match remove_result {
        Ok(output) => {
            if output.status.success() {
                println!("✓ Firewall rule '{}' removed successfully", rule_name);
            } else {
                eprintln!("Failed to remove firewall rule: {}", String::from_utf8_lossy(&output.stderr));
            }
        }
        Err(e) => {
            eprintln!("Failed to execute gsudo: {}", e);
        }
    }
    
    Ok(())
}
