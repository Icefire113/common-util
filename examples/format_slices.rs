use common_util::formatting::BinarySlice;
use common_util::formatting::FileSize;
use common_util::formatting::LowerCaseHexSlice;
use common_util::formatting::UpperCaseHexSlice;

fn main() {
    let bytes = [0xDE, 0xAD, 0xBE, 0xEF];

    println!("lower: {}", LowerCaseHexSlice(&bytes));
    println!("upper: {}", UpperCaseHexSlice(&bytes));
    println!("bin:   {}", BinarySlice(&bytes));

    let size: FileSize = "1536KiB".parse().unwrap();
    println!("size:  {} ({} bytes)", size, size.bytes());
}
