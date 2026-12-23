use rusqlite::{Connection, Result};

fn main() -> Result<()> {
    let db = Connection::open_in_memory()?;
    db.execute_batch(
        "CREATE VIRTUAL TABLE notes USING fts5(title, body, tokenize='unicode61 remove_diacritics 2');",
    )?;
    db.execute(
        "INSERT INTO notes(title, body) VALUES (?1, ?2)",
        ("Café de teste", "A documentação fictícia descreve the deployment pipeline."),
    )?;

    let accent_insensitive: i64 = db.query_row(
        "SELECT count(*) FROM notes WHERE notes MATCH 'cafe'",
        [],
        |row| row.get(0),
    )?;
    let english_term: i64 = db.query_row(
        "SELECT count(*) FROM notes WHERE notes MATCH 'deployment'",
        [],
        |row| row.get(0),
    )?;

    assert_eq!(accent_insensitive, 1, "FTS5 should ignore Portuguese diacritics");
    assert_eq!(english_term, 1, "FTS5 should index English terms");
    println!("SQLite FTS5 available: yes");
    println!("Accent-insensitive Portuguese query: PASS");
    println!("English full-text query: PASS");
    println!("SQLite version: {}", rusqlite::version());
    Ok(())
}
