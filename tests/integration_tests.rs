use rmatrix::*;
use std::fs::File;
use std::io::Write;
use tempfile::tempdir;

#[test]
fn test_weight_provider_from_file() {
    let dir = tempdir().unwrap();
    let file_path = dir.path().join("test_weights.txt");
    
    let mut file = File::create(&file_path).unwrap();
    writeln!(file, "# Test weights").unwrap();
    writeln!(file, "1.5").unwrap();
    writeln!(file, "-2.3").unwrap();
    writeln!(file, "0.0").unwrap();
    writeln!(file, "").unwrap(); // Empty line should be skipped
    writeln!(file, "4.7").unwrap();
    
    let mut provider = WeightProvider::from_file(&file_path).unwrap();
    
    // Test that we get characters from the formatted weights
    let first_chars: Vec<char> = (0..10).map(|_| provider.next_char()).collect();
    
    // Should contain digits, signs, and decimal points from the weights
    assert!(first_chars.iter().any(|&c| c.is_ascii_digit()));
    assert!(first_chars.iter().any(|&c| c == '+' || c == '-'));
    assert!(first_chars.iter().any(|&c| c == '.'));
}

#[test]
fn test_weight_provider_empty_file() {
    let dir = tempdir().unwrap();
    let file_path = dir.path().join("empty_weights.txt");
    
    let _file = File::create(&file_path).unwrap();
    
    let result = WeightProvider::from_file(&file_path);
    assert!(result.is_err());
}

#[test]
fn test_weight_provider_comment_only_file() {
    let dir = tempdir().unwrap();
    let file_path = dir.path().join("comment_weights.txt");
    
    let mut file = File::create(&file_path).unwrap();
    writeln!(file, "# Only comments").unwrap();
    writeln!(file, "# No actual weights").unwrap();
    
    let result = WeightProvider::from_file(&file_path);
    assert!(result.is_err());
}

#[test]
fn test_cli_args_bold_mode() {
    use clap::Parser;
    
    // Test no bold
    let args = Args::try_parse_from(&["rmatrix", "-n"]).unwrap();
    assert!(matches!(args.get_bold_mode(), BoldMode::None));
    
    // Test some bold
    let args = Args::try_parse_from(&["rmatrix", "-b"]).unwrap();
    assert!(matches!(args.get_bold_mode(), BoldMode::Some));
    
    // Test all bold (should override -b)
    let args = Args::try_parse_from(&["rmatrix", "-b", "-B"]).unwrap();
    assert!(matches!(args.get_bold_mode(), BoldMode::All));
    
    // Test no bold overrides others
    let args = Args::try_parse_from(&["rmatrix", "-b", "-B", "-n"]).unwrap();
    assert!(matches!(args.get_bold_mode(), BoldMode::None));
}

#[test]
fn test_cli_args_colors() {
    use clap::Parser;
    
    let test_cases = vec![
        ("green", MatrixColor::Green),
        ("red", MatrixColor::Red),
        ("blue", MatrixColor::Blue),
        ("white", MatrixColor::White),
        ("yellow", MatrixColor::Yellow),
        ("cyan", MatrixColor::Cyan),
        ("magenta", MatrixColor::Magenta),
        ("black", MatrixColor::Black),
    ];
    
    for (color_str, expected_color) in test_cases {
        let args = Args::try_parse_from(&["rmatrix", "-C", color_str]).unwrap();
        let actual_color = args.get_color();
        assert!(matches!(actual_color, expected_color));
    }
    
    // Test invalid color defaults to green
    let args = Args::try_parse_from(&["rmatrix", "-C", "purple"]).unwrap();
    assert!(matches!(args.get_color(), MatrixColor::Green));
}

#[test] 
fn test_cli_args_update_delay() {
    use clap::Parser;
    
    // Test default
    let args = Args::try_parse_from(&["rmatrix"]).unwrap();
    assert_eq!(args.update, 4);
    
    // Test custom value
    let args = Args::try_parse_from(&["rmatrix", "-u", "7"]).unwrap();
    assert_eq!(args.update, 7);
}

#[test]
fn test_weight_provider_cycling() {
    let dir = tempdir().unwrap();
    let file_path = dir.path().join("cycle_weights.txt");
    
    let mut file = File::create(&file_path).unwrap();
    writeln!(file, "1.0").unwrap();
    writeln!(file, "2.0").unwrap();
    
    let mut provider = WeightProvider::from_file(&file_path).unwrap();
    
    // Get all characters from first weight (should be "+1.00")
    let first_weight_chars: Vec<char> = (0..5).map(|_| provider.next_char()).collect();
    let first_weight_str: String = first_weight_chars.iter().collect();
    assert!(first_weight_str.contains("1.00"));
    
    // Get all characters from second weight (should be "+2.00") 
    let second_weight_chars: Vec<char> = (0..5).map(|_| provider.next_char()).collect();
    let second_weight_str: String = second_weight_chars.iter().collect();
    assert!(second_weight_str.contains("2.00"));
    
    // Should cycle back to first weight
    let third_weight_chars: Vec<char> = (0..5).map(|_| provider.next_char()).collect();
    let third_weight_str: String = third_weight_chars.iter().collect();
    assert!(third_weight_str.contains("1.00"));
}