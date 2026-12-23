use rusqlite::{Connection, Result};

fn exercise_fts5() -> Result<(i64, i64)> {
    let db = Connection::open_in_memory()?;
    db.execute_batch(
        "CREATE VIRTUAL TABLE notes USING fts5(title, body, tokenize='unicode61 remove_diacritics 2');",
    )?;
    db.execute(
        "INSERT INTO notes(title, body) VALUES (?1, ?2)",
        (
            "Café de teste",
            "A documentação fictícia descreve the deployment pipeline.",
        ),
    )?;
    let pt = db.query_row(
        "SELECT count(*) FROM notes WHERE notes MATCH 'cafe'",
        [],
        |row| row.get(0),
    )?;
    let en = db.query_row(
        "SELECT count(*) FROM notes WHERE notes MATCH 'deployment'",
        [],
        |row| row.get(0),
    )?;
    Ok((pt, en))
}

fn main() -> Result<()> {
    let (pt, en) = exercise_fts5()?;
    assert_eq!(
        pt, 1,
        "Portuguese diacritics should be ignored"
    );
    assert_eq!(en, 1, "English terms should be indexed");
    println!("SQLite FTS5 available: yes");
    println!("Accent-insensitive Portuguese query: PASS");
    println!("English full-text query: PASS");
    println!("SQLite version: {}", rusqlite::version());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::exercise_fts5;

    #[test]
    fn fts5_matches_portuguese_without_diacritics_and_english() {
        let (pt, en) = exercise_fts5().expect("FTS5 should work");
        assert_eq!(pt, 1);
        assert_eq!(en, 1);
    }
}
