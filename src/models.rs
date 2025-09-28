use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ColumnType {
    FirstName,
    LastName,
    PhoneNumber,
    Address,
    ZipCode,
    City,
    Country,
    CountryCode,
    String,
    Number,
    Decimal,
    Date,
    Datetime,
    Time,
    Boolean,
    Url,
}

impl fmt::Display for ColumnType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ColumnType::FirstName => write!(f, "First Name"),
            ColumnType::LastName => write!(f, "Last Name"),
            ColumnType::PhoneNumber => write!(f, "Phone Number"),
            ColumnType::Address => write!(f, "Address"),
            ColumnType::ZipCode => write!(f, "Zip Code"),
            ColumnType::City => write!(f, "City"),
            ColumnType::Country => write!(f, "Country"),
            ColumnType::CountryCode => write!(f, "Country Code"),
            ColumnType::String => write!(f, "String"),
            ColumnType::Number => write!(f, "Number"),
            ColumnType::Decimal => write!(f, "Decimal"),
            ColumnType::Date => write!(f, "Date"),
            ColumnType::Datetime => write!(f, "Datetime"),
            ColumnType::Time => write!(f, "Time"),
            ColumnType::Boolean => write!(f, "Boolean"),
            ColumnType::Url => write!(f, "URL"),
        }
    }
}

impl ColumnType {
    pub fn all_types() -> Vec<ColumnType> {
        vec![
            ColumnType::FirstName,
            ColumnType::LastName,
            ColumnType::PhoneNumber,
            ColumnType::Address,
            ColumnType::ZipCode,
            ColumnType::City,
            ColumnType::Country,
            ColumnType::CountryCode,
            ColumnType::String,
            ColumnType::Number,
            ColumnType::Decimal,
            ColumnType::Date,
            ColumnType::Datetime,
            ColumnType::Time,
            ColumnType::Boolean,
            ColumnType::Url,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Column {
    pub name: String,
    pub column_type: ColumnType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsvConfig {
    pub custom_name: String,
    pub email_domain: String,
    pub custom_header: Option<String>,
    pub columns: Vec<Column>,
    pub row_count: usize,
}

impl Default for CsvConfig {
    fn default() -> Self {
        Self {
            custom_name: "generated_csv".to_string(),
            email_domain: "example.org".to_string(),
            custom_header: None,
            columns: vec![],
            row_count: 10,
        }
    }
}

impl CsvConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.row_count < 1 || self.row_count > 1000 {
            return Err("Row count must be between 1 and 1000".to_string());
        }

        if self.columns.len() > 24 {
            return Err("Maximum 24 custom columns allowed (25 total including email)".to_string());
        }

        if self.custom_name.is_empty() {
            return Err("Custom name cannot be empty".to_string());
        }

        Ok(())
    }

    pub fn total_columns(&self) -> usize {
        1 + self.columns.len() // Email column + custom columns
    }
}
