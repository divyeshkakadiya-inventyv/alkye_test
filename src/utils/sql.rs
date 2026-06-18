pub struct Database {
    pub db : sqlx::SqlitePool,
}

impl Database {
    pub async fn new(database_url: &str) -> Self {
        let db = sqlx::SqlitePool::connect(database_url).await.unwrap();
        Database { db }
    }

    pub async fn execute(&self, query: &str) -> Result<(), sqlx::Error> {
        sqlx::query(query).execute(&self.db).await?;
        Ok(())
    }

    pub async fn query(&self, query: &str) -> Result<sqlx::sqlite::SqliteRow, sqlx::Error> {
        let row = sqlx::query(query).fetch_one(&self.db).await?;
        Ok(row)
    }

    pub async fn query_all(&self, query: &str) -> Result<Vec<sqlx::sqlite::SqliteRow>, sqlx::Error> {
        let rows = sqlx::query(query).fetch_all(&self.db).await?;
        Ok(rows)
    }
    
}