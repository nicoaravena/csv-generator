# CSV Generator

A customizable CSV file generator built in Rust that can be used both as a command-line tool and as a WebAssembly module.

## Features

- Generate CSV files with customizable columns and data types
- Support for 16 different column types including personal information, dates, numbers, and more
- Custom email generation with configurable domain
- Custom header support
- Configurable number of rows (1-1000)
- Maximum of 25 columns (including email column)
- Automatic file naming with timestamp
- Both CLI and WebAssembly interfaces

## Column Types

1. **FirstName** - Random first names
2. **LastName** - Random last names
3. **PhoneNumber** - Random phone numbers
4. **Address** - Random street addresses
5. **ZipCode** - Random zip codes
6. **City** - Random city names
7. **Country** - Random country names
8. **CountryCode** - Random country codes
9. **String** - Random text strings
10. **Number** - Random integers (1-10000)
11. **Decimal** - Random decimal numbers (0-1000)
12. **Date** - Random dates (YYYY-MM-DD format)
13. **Datetime** - Random date and time (YYYY-MM-DD HH:MM:SS format)
14. **Time** - Random times (HH:MM:SS format)
15. **Boolean** - Random true/false values
16. **URL** - Random URLs

## Installation

### Prerequisites

- Rust 1.70+ installed
- For WebAssembly: `wasm-pack` installed (`cargo install wasm-pack`)

### Building

```bash
# Clone the repository
git clone <repository-url>
cd csv-generator

# Build the CLI tool
cargo build --release

# Build WebAssembly module
wasm-pack build --target web --out-dir pkg
```

## Usage

### Command Line Interface

#### Interactive Mode

```bash
cargo run -- interactive
```

This will guide you through the process of creating a CSV file with prompts for:
- Custom file name
- Email domain
- Number of rows
- Additional columns

#### Command Line Arguments

```bash
cargo run -- generate --filename "my_data" --domain "company.com" --rows 100 --column "Name:FirstName" --column "Surname:LastName" --column "Phone:PhoneNumber" --path "/path/to/output"
```

Available options:
- `--filename` or `-f`: Custom filename for the CSV file (default: "generated_csv")
- `--domain` or `-d`: Email domain (default: "example.org")
- `--rows` or `-r`: Number of rows to generate (default: 10)
- `--column` or `-c`: Add a column in format "name:type" (can be used multiple times, max 24 columns)
- `--path` or `-p`: Output path for the CSV file (default: XDG Documents folder, must exist)

### WebAssembly Usage

The WebAssembly module can be used in web applications. Here's a basic example:

```javascript
import init, { CsvConfig, get_available_column_types } from './pkg/csv_generator.js';

async function run() {
    await init();

    // Create a new CSV configuration
    const config = new CsvConfig();

    // Set properties
    config.custom_name = "web_generated";
    config.email_domain = "example.com";
    config.num_rows = 50;
    config.custom_header = "Generated from web interface";

    // Add columns
    config.add_column("First Name", "FirstName");
    config.add_column("Last Name", "LastName");
    config.add_column("Email", "String");

    // Generate CSV content
    const csvContent = config.generate_csv();
    console.log(csvContent);

    // Get available column types
    const columnTypes = JSON.parse(get_available_column_types());
    console.log("Available column types:", columnTypes);
}

run();
```

## File Output

Generated CSV files are saved with the following naming convention:
`{custom_name}_{YYYYMMDD}_{HHMMSS}.csv`

For example: `my_data_20231215_143022.csv`

## Examples

### Basic CSV with email and names

```bash
cargo run -- generate --filename "contacts" --rows 50 --column "First Name:FirstName" --column "Last Name:LastName"
```

### CSV with multiple data types

```bash
cargo run -- generate --filename "employees" --domain "company.com" --rows 100 --column "Name:FirstName" --column "Surname:LastName" --column "Phone:PhoneNumber" --column "Address:Address" --column "Salary:Decimal" --column "Hire Date:Date" --column "Active:Boolean"
```

### CSV with custom output path

```bash
cargo run -- generate --filename "reports" --rows 50 --path "/home/user/reports/2024" --column "Name:FirstName" --column "Score:Number"
```

## Development

### Running Tests

```bash
cargo test
```

### Building for Production

```bash
# CLI tool
cargo build --release

# WebAssembly
wasm-pack build --target web --out-dir pkg --release
```

## License

This project is licensed under the MIT License.
