use crate::models::{Column, ColumnType, CsvConfig};
use crate::generator::DataGenerator;
use clap::{Parser, Subcommand};
use std::fs;
use std::io::{self, Write};

#[derive(Parser)]
#[command(name = "csv-generator")]
#[command(about = "A customizable CSV generator")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Generate CSV interactively
    Interactive,
    /// Generate CSV with command line arguments
    Generate {
        /// Custom name for the CSV file
        #[arg(short, long, default_value = "generated_csv")]
        name: String,
        /// Email domain (default: example.org)
        #[arg(short, long, default_value = "example.org")]
        domain: String,
        /// Number of rows to generate (1-1000)
        #[arg(short, long, default_value = "10")]
        rows: usize,
        /// Custom header comment
        #[arg(long)]
        header: Option<String>,
        /// Column definitions in format "name:type,name:type"
        #[arg(short, long)]
        columns: Option<String>,
    },
}

impl Cli {
    pub fn run() -> Result<(), Box<dyn std::error::Error>> {
        let cli = Cli::parse();
        
        match cli.command {
            Commands::Interactive => {
                Self::interactive_mode()?;
            }
            Commands::Generate { name, domain, rows, header, columns } => {
                Self::generate_mode(name, domain, rows, header, columns)?;
            }
        }
        
        Ok(())
    }

    fn interactive_mode() -> Result<(), Box<dyn std::error::Error>> {
        println!("=== CSV Generator Interactive Mode ===");
        
        let mut config = CsvConfig::new();
        
        // Get custom name
        print!("Enter custom name for CSV file (default: generated_csv): ");
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let name = input.trim();
        if !name.is_empty() {
            config.custom_name = name.to_string();
        }
        
        // Get email domain
        print!("Enter email domain (default: example.org): ");
        io::stdout().flush()?;
        input.clear();
        io::stdin().read_line(&mut input)?;
        let domain = input.trim();
        if !domain.is_empty() {
            config.email_domain = domain.to_string();
        }
        
        // Get custom header
        print!("Enter custom header (optional, press Enter to skip): ");
        io::stdout().flush()?;
        input.clear();
        io::stdin().read_line(&mut input)?;
        let header = input.trim();
        if !header.is_empty() {
            config.custom_header = Some(header.to_string());
        }
        
        // Get number of rows
        loop {
            print!("Enter number of rows (1-1000, default: 10): ");
            io::stdout().flush()?;
            input.clear();
            io::stdin().read_line(&mut input)?;
            let rows_str = input.trim();
            
            if rows_str.is_empty() {
                break; // Use default
            }
            
            match rows_str.parse::<usize>() {
                Ok(rows) if rows >= 1 && rows <= 1000 => {
                    config.row_count = rows;
                    break;
                }
                _ => {
                    println!("Invalid input. Please enter a number between 1 and 1000.");
                }
            }
        }
        
        // Add columns
        println!("\nAvailable column types:");
        for (i, column_type) in ColumnType::all_types().iter().enumerate() {
            println!("  {}: {}", i + 1, column_type);
        }
        
        loop {
            println!("\nCurrent columns: {}", config.columns.len());
            if config.columns.len() >= 24 {
                println!("Maximum columns reached (24 custom + 1 email = 25 total)");
                break;
            }
            
            print!("Add a column? (y/n): ");
            io::stdout().flush()?;
            input.clear();
            io::stdin().read_line(&mut input)?;
            
            if input.trim().to_lowercase() != "y" {
                break;
            }
            
            // Get column name
            print!("Enter column name: ");
            io::stdout().flush()?;
            input.clear();
            io::stdin().read_line(&mut input)?;
            let column_name = input.trim().to_string();
            
            if column_name.is_empty() {
                println!("Column name cannot be empty");
                continue;
            }
            
            // Get column type
            print!("Enter column type number (1-{}): ", ColumnType::all_types().len());
            io::stdout().flush()?;
            input.clear();
            io::stdin().read_line(&mut input)?;
            
            match input.trim().parse::<usize>() {
                Ok(n) if n >= 1 && n <= ColumnType::all_types().len() => {
                    let column_type = ColumnType::all_types()[n - 1].clone();
                    config.columns.push(Column {
                        name: column_name,
                        column_type,
                    });
                    println!("Added column: {} ({})", column_name, column_type);
                }
                _ => {
                    println!("Invalid column type number");
                }
            }
        }
        
        // Generate CSV
        Self::generate_and_save_csv(&config)?;
        
        Ok(())
    }

    fn generate_mode(
        name: String,
        domain: String,
        rows: usize,
        header: Option<String>,
        columns: Option<String>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut config = CsvConfig {
            custom_name: name,
            email_domain: domain,
            custom_header: header,
            columns: vec![],
            row_count: rows,
        };
        
        // Parse columns if provided
        if let Some(columns_str) = columns {
            for column_def in columns_str.split(',') {
                let parts: Vec<&str> = column_def.split(':').collect();
                if parts.len() == 2 {
                    let column_name = parts[0].trim();
                    let column_type_str = parts[1].trim();
                    
                    // Find matching column type
                    if let Some(column_type) = ColumnType::all_types()
                        .iter()
                        .find(|ct| ct.to_string().to_lowercase().replace(" ", "_") == column_type_str.to_lowercase())
                        .cloned()
                    {
                        config.columns.push(Column {
                            name: column_name.to_string(),
                            column_type,
                        });
                    } else {
                        return Err(format!("Unknown column type: {}", column_type_str).into());
                    }
                }
            }
        }
        
        Self::generate_and_save_csv(&config)?;
        Ok(())
    }

    fn generate_and_save_csv(config: &CsvConfig) -> Result<(), Box<dyn std::error::Error>> {
        let mut generator = DataGenerator::new();
        
        println!("Generating CSV with {} rows and {} columns...", 
                config.row_count, config.total_columns());
        
        let csv_content = generator.generate_csv(config)?;
        let filename = generator.generate_filename(config);
        
        fs::write(&filename, csv_content)?;
        
        println!("CSV file generated successfully: {}", filename);
        Ok(())
    }
}
