use csv_generator::{CsvConfig, ColumnType};

#[test]
fn test_basic_csv_generation() {
    let mut config = CsvConfig::new();
    config.custom_name = "test".to_string();
    config.num_rows = 5;

    let result = config.generate_csv();
    assert!(result.is_ok());

    let csv_content = result.unwrap();
    let lines: Vec<&str> = csv_content.lines().collect();

    // Should have header + 5 data rows = 6 lines total
    assert_eq!(lines.len(), 6);

    // First line should be the header
    assert_eq!(lines[0], "Email");

    // Check that we have email addresses
    for i in 1..=5 {
        assert!(lines[i].contains("@example.org"));
    }
}

#[test]
fn test_csv_with_columns() {
    let mut config = CsvConfig::new();
    config.custom_name = "test".to_string();
    config.num_rows = 3;

    config.add_column("First Name".to_string(), ColumnType::FirstName).unwrap();
    config.add_column("Last Name".to_string(), ColumnType::LastName).unwrap();

    let result = config.generate_csv();
    assert!(result.is_ok());

    let csv_content = result.unwrap();
    let lines: Vec<&str> = csv_content.lines().collect();

    // Should have header + 3 data rows = 4 lines total
    assert_eq!(lines.len(), 4);

    // First line should be the header with all columns
    assert_eq!(lines[0], "Email,First Name,Last Name");

    // Check that each data row has 3 columns
    for i in 1..=3 {
        let columns: Vec<&str> = lines[i].split(',').collect();
        assert_eq!(columns.len(), 3);
    }
}

#[test]
fn test_custom_header() {
    let mut config = CsvConfig::new();
    config.custom_name = "test".to_string();
    config.num_rows = 2;
    config.custom_header = Some("Test data for validation".to_string());

    let result = config.generate_csv();
    assert!(result.is_ok());

    let csv_content = result.unwrap();
    let lines: Vec<&str> = csv_content.lines().collect();

    // Should have custom header + CSV header + 2 data rows = 4 lines total
    assert_eq!(lines.len(), 4);

    // First line should be the custom header
    assert_eq!(lines[0], "# Test data for validation");

    // Second line should be the CSV header
    assert_eq!(lines[1], "Email");
}

#[test]
fn test_custom_domain() {
    let mut config = CsvConfig::new();
    config.custom_name = "test".to_string();
    config.email_domain = "custom.com".to_string();
    config.num_rows = 2;

    let result = config.generate_csv();
    assert!(result.is_ok());

    let csv_content = result.unwrap();
    let lines: Vec<&str> = csv_content.lines().collect();

    // Check that email addresses use the custom domain
    for i in 1..=2 {
        assert!(lines[i].contains("@custom.com"));
    }
}

#[test]
fn test_validation() {
    let mut config = CsvConfig::new();

    // Test invalid number of rows
    config.num_rows = 0;
    assert!(config.validate().is_err());

    config.num_rows = 1001;
    assert!(config.validate().is_err());

    config.num_rows = 100;
    assert!(config.validate().is_ok());

    // Test too many columns (25 total including email = 24 additional columns)
    for i in 0..24 {
        config.add_column(format!("Column{}", i), ColumnType::String).unwrap();
    }
    // 24 additional columns + 1 email column = 25 total, should be valid
    assert!(config.validate().is_ok());

    // Try to add one more column to exceed the limit
    let result = config.add_column("ExtraColumn".to_string(), ColumnType::String);
    assert!(result.is_err());
    assert!(config.validate().is_ok()); // Should still be valid since the column wasn't added
}

#[test]
fn test_all_column_types() {
    let mut config = CsvConfig::new();
    config.custom_name = "test".to_string();
    config.num_rows = 1;

    // Add one of each column type
    config.add_column("First Name".to_string(), ColumnType::FirstName).unwrap();
    config.add_column("Last Name".to_string(), ColumnType::LastName).unwrap();
    config.add_column("Phone".to_string(), ColumnType::PhoneNumber).unwrap();
    config.add_column("Address".to_string(), ColumnType::Address).unwrap();
    config.add_column("Zip".to_string(), ColumnType::ZipCode).unwrap();
    config.add_column("City".to_string(), ColumnType::City).unwrap();
    config.add_column("Country".to_string(), ColumnType::Country).unwrap();
    config.add_column("Country Code".to_string(), ColumnType::CountryCode).unwrap();
    config.add_column("Text".to_string(), ColumnType::String).unwrap();
    config.add_column("Number".to_string(), ColumnType::Number).unwrap();
    config.add_column("Decimal".to_string(), ColumnType::Decimal).unwrap();
    config.add_column("Date".to_string(), ColumnType::Date).unwrap();
    config.add_column("DateTime".to_string(), ColumnType::Datetime).unwrap();
    config.add_column("Time".to_string(), ColumnType::Time).unwrap();
    config.add_column("Boolean".to_string(), ColumnType::Boolean).unwrap();
    config.add_column("URL".to_string(), ColumnType::Url).unwrap();

    let result = config.generate_csv();
    assert!(result.is_ok());

    let csv_content = result.unwrap();
    let lines: Vec<&str> = csv_content.lines().collect();

    // Should have header + 1 data row = 2 lines total
    assert_eq!(lines.len(), 2);

    // Check that the data row has all columns (email + 16 additional columns = 17 total)
    let data_columns: Vec<&str> = lines[1].split(',').collect();
    assert_eq!(data_columns.len(), 17);
}
