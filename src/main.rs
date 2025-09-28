use clap::{Parser, Subcommand};
use csv_generator::{CsvConfig, ColumnType};
use std::io::{self, Write};
use std::fs;

#[derive(Parser)]
#[command(name = "csv-generator")]
#[command(about = "A customizable CSV file generator")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a CSV file interactively
    Interactive,
    /// Generate a CSV file with command line arguments
    Generate {
        /// Custom filename for the CSV file
        #[arg(short, long, default_value = "generated_csv")]
        filename: String,
        /// Email domain (default: example.org)
        #[arg(short, long, default_value = "example.org")]
        domain: String,
        /// Number of rows to generate (1-1000)
        #[arg(short, long, default_value = "10")]
        rows: usize,
        /// Add a column (format: name:type). Supported types: FirstName, LastName, PhoneNumber, Address, ZipCode, City, Country, CountryCode, String, Number, Decimal, Date, Datetime, Time, Boolean, URL. Max 24 columns.
        #[arg(short, long, action = clap::ArgAction::Append)]
        column: Vec<String>,
        /// Output path for the CSV file (default: XDG Documents folder)
        #[arg(short, long)]
        path: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Interactive => run_interactive(),
        Commands::Generate { filename, domain, rows, column, path } => {
            run_generate(filename, domain, rows, column, path);
        }
    }
}

fn run_interactive() {
    println!("Welcome to CSV Generator!");
    println!("This tool will help you create a customizable CSV file.\n");

    let mut config = CsvConfig::new();

    // Get custom filename
    print!("Enter custom filename for the CSV file (default: generated_csv): ");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let filename = input.trim();
    if !filename.is_empty() {
        config.custom_name = filename.to_string();
    }

    // Get email domain
    print!("Enter email domain (default: example.org): ");
    io::stdout().flush().unwrap();
    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let domain = input.trim();
    if !domain.is_empty() {
        config.email_domain = domain.to_string();
    }

    // Get number of rows
    loop {
        print!("Enter number of rows to generate (1-1000, default: 10): ");
        io::stdout().flush().unwrap();
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        let rows_str = input.trim();

        if rows_str.is_empty() {
            break;
        }

        match rows_str.parse::<usize>() {
            Ok(rows) if rows >= 1 && rows <= 1000 => {
                config.num_rows = rows;
                break;
            }
            _ => println!("Please enter a number between 1 and 1000."),
        }
    }


    // Add columns
    println!("\nAvailable column types:");
    println!("1. FirstName    2. LastName     3. PhoneNumber   4. Address");
    println!("5. ZipCode      6. City         7. Country       8. CountryCode");
    println!("9. String      10. Number      11. Decimal      12. Date");
    println!("13. Datetime   14. Time        15. Boolean      16. URL");
    println!("\nYou can add up to 24 additional columns (25 total including email).");

    loop {
        print!("\nAdd a column? (y/n): ");
        io::stdout().flush().unwrap();
        input.clear();
        io::stdin().read_line(&mut input).unwrap();

        if input.trim().to_lowercase() != "y" {
            break;
        }

        if config.columns.len() >= 24 {
            println!("Maximum number of columns reached (25 total including email).");
            break;
        }

        print!("Enter column name: ");
        io::stdout().flush().unwrap();
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        let column_name = input.trim().to_string();

        if column_name.is_empty() {
            println!("Column name cannot be empty.");
            continue;
        }

        print!("Enter column type (1-16): ");
        io::stdout().flush().unwrap();
        input.clear();
        io::stdin().read_line(&mut input).unwrap();

        let column_type = match input.trim().parse::<usize>() {
            Ok(1) => ColumnType::FirstName,
            Ok(2) => ColumnType::LastName,
            Ok(3) => ColumnType::PhoneNumber,
            Ok(4) => ColumnType::Address,
            Ok(5) => ColumnType::ZipCode,
            Ok(6) => ColumnType::City,
            Ok(7) => ColumnType::Country,
            Ok(8) => ColumnType::CountryCode,
            Ok(9) => ColumnType::String,
            Ok(10) => ColumnType::Number,
            Ok(11) => ColumnType::Decimal,
            Ok(12) => ColumnType::Date,
            Ok(13) => ColumnType::Datetime,
            Ok(14) => ColumnType::Time,
            Ok(15) => ColumnType::Boolean,
            Ok(16) => ColumnType::Url,
            _ => {
                println!("Invalid column type. Please enter a number between 1 and 16.");
                continue;
            }
        };

        match config.add_column(column_name, column_type) {
            Ok(_) => println!("Column added successfully!"),
            Err(e) => println!("Error adding column: {}", e),
        }
    }

    // Generate and save CSV
    match config.save_csv() {
        Ok(filename) => {
            println!("\nCSV file generated successfully: {}", filename);
            println!("The file contains {} rows of data.", config.num_rows);
        }
        Err(e) => {
            eprintln!("Error generating CSV: {}", e);
        }
    }
}

fn run_generate(filename: String, domain: String, rows: usize, columns: Vec<String>, path: Option<String>) {
    let mut config = CsvConfig {
        custom_name: filename,
        email_domain: domain,
        num_rows: rows,
        custom_header: None,
        columns: vec![],
    };

    // Parse columns
    for column_str in columns {
        let parts: Vec<&str> = column_str.split(':').collect();
        if parts.len() != 2 {
            eprintln!("Invalid column format: {}. Use format 'name:type'", column_str);
            continue;
        }

        let column_name = parts[0].to_string();
        let column_type = match parts[1] {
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
            _ => {
                eprintln!("Invalid column type: {}. Available types: FirstName, LastName, PhoneNumber, Address, ZipCode, City, Country, CountryCode, String, Number, Decimal, Date, Datetime, Time, Boolean, URL", parts[1]);
                continue;
            }
        };

        if let Err(e) = config.add_column(column_name, column_type) {
            eprintln!("Error adding column: {}", e);
        }
    }

    // Determine output path
    let output_path = match path {
        Some(p) => p,
        None => {
            // Default to XDG Documents folder
            dirs::document_dir()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| ".".to_string())
        }
    };

    // Check if the path exists
    if !fs::metadata(&output_path).map(|m| m.is_dir()).unwrap_or(false) {
        eprintln!("Error: Path '{}' does not exist or is not a directory", output_path);
        std::process::exit(1);
    }

    // Generate and save CSV
    match config.save_csv_to_dir(&output_path) {
        Ok(filepath) => {
            println!("CSV file generated successfully: {}", filepath);
            println!("The file contains {} rows of data.", config.num_rows);
        }
        Err(e) => {
            eprintln!("Error generating CSV: {}", e);
            std::process::exit(1);
        }
    }
}
