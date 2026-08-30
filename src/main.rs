use rustydb::Database;
use std::io;

fn main() -> io::Result<()> {
    let mut db = Database::open("data.db")?;

    println!("Before: {:?}", db.get("language"));

    db.put("language", "Rust")?;

    println!("After: {:?}", db.get("language"));

    Ok(())
}
