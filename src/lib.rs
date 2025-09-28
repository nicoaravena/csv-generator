use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use chrono::Local;
use rand::Rng;
use fake::Fake;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
mod wasm;

#[derive(Debug, Clone, Serialize, Deserialize)]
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

impl ColumnType {
    pub fn generate_data(&self) -> String {
        match self {
            ColumnType::FirstName => fake::faker::name::en::FirstName().fake::<String>(),
            ColumnType::LastName => fake::faker::name::en::LastName().fake::<String>(),
            ColumnType::PhoneNumber => fake::faker::phone_number::en::PhoneNumber().fake::<String>(),
            ColumnType::Address => {
                let street_number: u16 = (1..=9999).fake();
                let street_name: String = fake::faker::address::en::StreetName().fake();
                format!("{} {}", street_number, street_name)
            },
            ColumnType::ZipCode => fake::faker::address::en::ZipCode().fake::<String>(),
            ColumnType::City => fake::faker::address::en::CityName().fake::<String>(),
            ColumnType::Country => fake::faker::address::en::CountryName().fake::<String>(),
            ColumnType::CountryCode => fake::faker::address::en::CountryCode().fake::<String>(),
            ColumnType::String => {
                let words: Vec<String> = (1..=rand::thread_rng().gen_range(1..=5))
                    .map(|_| fake::faker::lorem::en::Word().fake::<String>())
                    .collect();
                words.join(" ")
            },
            ColumnType::Number => rand::thread_rng().gen_range(1..=10000).to_string(),
            ColumnType::Decimal => format!("{:.2}", rand::thread_rng().gen_range(0.0..=1000.0)),
            ColumnType::Date => {
                let year = rand::thread_rng().gen_range(2020..=2024);
                let month = rand::thread_rng().gen_range(1..=12);
                let day = rand::thread_rng().gen_range(1..=28);
                format!("{:04}-{:02}-{:02}", year, month, day)
            },
            ColumnType::Datetime => {
                let year = rand::thread_rng().gen_range(2020..=2024);
                let month = rand::thread_rng().gen_range(1..=12);
                let day = rand::thread_rng().gen_range(1..=28);
                let hour = rand::thread_rng().gen_range(0..=23);
                let minute = rand::thread_rng().gen_range(0..=59);
                let second = rand::thread_rng().gen_range(0..=59);
                format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", year, month, day, hour, minute, second)
            },
            ColumnType::Time => {
                let hour = rand::thread_rng().gen_range(0..=23);
                let minute = rand::thread_rng().gen_range(0..=59);
                let second = rand::thread_rng().gen_range(0..=59);
                format!("{:02}:{:02}:{:02}", hour, minute, second)
            },
            ColumnType::Boolean => rand::thread_rng().gen_bool(0.5).to_string(),
            ColumnType::Url => {
                let domain: String = fake::faker::internet::en::DomainSuffix().fake();
                let path: String = fake::faker::lorem::en::Word().fake();
                format!("https://www.{}/{}", domain, path)
            },
        }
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
    pub num_rows: usize,
    pub custom_header: Option<String>,
    pub columns: Vec<Column>,
}

impl Default for CsvConfig {
    fn default() -> Self {
        Self {
            custom_name: "generated_csv".to_string(),
            email_domain: "example.org".to_string(),
            num_rows: 10,
            custom_header: None,
            columns: vec![],
        }
    }
}

impl CsvConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_column(&mut self, name: String, column_type: ColumnType) -> Result<(), String> {
        self.add_column_internal(name, column_type)
    }

    fn add_column_internal(&mut self, name: String, column_type: ColumnType) -> Result<(), String> {
        if self.columns.len() >= 24 {
            return Err("Maximum of 25 columns allowed (including email column)".to_string());
        }
        self.columns.push(Column { name, column_type });
        Ok(())
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.num_rows < 1 || self.num_rows > 1000 {
            return Err("Number of rows must be between 1 and 1000".to_string());
        }
        if self.columns.len() > 24 {
            return Err("Maximum of 25 columns allowed (including email column)".to_string());
        }
        Ok(())
    }

    pub fn generate_csv(&self) -> Result<String, String> {
        self.generate_csv_internal()
    }

    fn generate_csv_internal(&self) -> Result<String, String> {
        self.validate()?;

        let mut csv_content = String::new();

        // Add custom header if provided
        if let Some(header) = &self.custom_header {
            csv_content.push_str(&format!("# {}\n", header));
        }

        // Generate header row
        let mut headers = vec!["Email".to_string()];
        for column in &self.columns {
            headers.push(column.name.clone());
        }
        csv_content.push_str(&headers.join(","));
        csv_content.push('\n');

        // Generate data rows
        for _ in 0..self.num_rows {
            let mut row = vec![self.generate_email()];
            for column in &self.columns {
                row.push(column.column_type.generate_data());
            }
            csv_content.push_str(&row.join(","));
            csv_content.push('\n');
        }

        Ok(csv_content)
    }

    pub fn save_csv(&self) -> Result<String, String> {
        self.save_csv_to_dir(".")
    }

    pub fn save_csv_to_dir(&self, output_dir: &str) -> Result<String, String> {
        let csv_content = self.generate_csv()?;
        let now = Local::now();
        let filename = format!("{}_{}.csv",
            self.custom_name,
            now.format("%Y%m%d_%H%M%S")
        );

        let filepath = if output_dir == "." {
            filename.clone()
        } else {
            format!("{}/{}", output_dir.trim_end_matches('/'), filename)
        };

        let mut file = File::create(&filepath)
            .map_err(|e| format!("Failed to create file: {}", e))?;

        file.write_all(csv_content.as_bytes())
            .map_err(|e| format!("Failed to write file: {}", e))?;

        Ok(filepath)
    }

    fn generate_email(&self) -> String {
        let random_string: String = (0..30)
            .map(|_| {
                let chars = "abcdefghijklmnopqrstuvwxyz0123456789";
                let idx = rand::thread_rng().gen_range(0..chars.len());
                chars.chars().nth(idx).unwrap()
            })
            .collect();

        format!("{}@{}", random_string, self.email_domain)
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub struct CsvConfigWrapper {
    config: CsvConfig,
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
impl CsvConfigWrapper {
    #[wasm_bindgen(constructor)]
    pub fn new() -> CsvConfigWrapper {
        CsvConfigWrapper {
            config: CsvConfig::new(),
        }
    }

    #[wasm_bindgen(getter)]
    pub fn custom_name(&self) -> String {
        self.config.custom_name.clone()
    }

    #[wasm_bindgen(setter)]
    pub fn set_custom_name(&mut self, name: String) {
        self.config.custom_name = name;
    }

    #[wasm_bindgen(getter)]
    pub fn email_domain(&self) -> String {
        self.config.email_domain.clone()
    }

    #[wasm_bindgen(setter)]
    pub fn set_email_domain(&mut self, domain: String) {
        self.config.email_domain = domain;
    }

    #[wasm_bindgen(getter)]
    pub fn num_rows(&self) -> usize {
        self.config.num_rows
    }

    #[wasm_bindgen(setter)]
    pub fn set_num_rows(&mut self, rows: usize) {
        self.config.num_rows = rows;
    }


    #[wasm_bindgen]
    pub fn add_column(&mut self, name: String, column_type: String) -> Result<(), JsValue> {
        let col_type = match column_type.as_str() {
            "FirstName" => ColumnType::FirstName,
            "LastName" => ColumnType::LastName,
            "PhoneNumber" => ColumnType::PhoneNumber,
            "Address" => ColumnType::Address,
            "ZipCode" => ColumnType::ZipCode,
            "City" => ColumnType::City,
            "Country" => ColumnType::Country,
            "CountryCode" => ColumnType::CountryCode,
            "String" => ColumnType::String,
            "Number" => ColumnType::Number,
            "Decimal" => ColumnType::Decimal,
            "Date" => ColumnType::Date,
            "Datetime" => ColumnType::Datetime,
            "Time" => ColumnType::Time,
            "Boolean" => ColumnType::Boolean,
            "Url" => ColumnType::Url,
            _ => return Err(JsValue::from_str("Invalid column type")),
        };

        self.config.add_column_internal(name, col_type)
            .map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen]
    pub fn generate_csv(&self) -> Result<String, JsValue> {
        self.config.generate_csv_internal()
            .map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen]
    pub fn get_columns(&self) -> String {
        serde_json::to_string(&self.config.columns).unwrap_or_default()
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn get_available_column_types() -> String {
    let types = vec![
        "FirstName", "LastName", "PhoneNumber", "Address", "ZipCode",
        "City", "Country", "CountryCode", "String", "Number", "Decimal",
        "Date", "Datetime", "Time", "Boolean", "Url"
    ];
    serde_json::to_string(&types).unwrap_or_default()
}
