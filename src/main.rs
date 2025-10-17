use chrono::{DateTime, Local, Utc};

fn main() {
    // Get current time in UTC and Local timezone
    let utc_now: DateTime<Utc> = Utc::now();
    let local_now: DateTime<Local> = Local::now();
    
    // Format times in ISO-8601 format
    let utc_formatted = utc_now.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string();
    let local_formatted = local_now.format("%Y-%m-%dT%H:%M:%S%.3f%:z").to_string();
    
    // Print in the requested format
    println!("UTC: {}", utc_formatted);
    println!("LOCAL: {}", local_formatted);
}