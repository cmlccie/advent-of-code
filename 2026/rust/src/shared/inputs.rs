use std::fs::read_to_string;
use std::path::Path;

/*-------------------------------------------------------------------------------------------------
  Inputs
-------------------------------------------------------------------------------------------------*/

pub fn get_input<P: AsRef<Path> + ?Sized>(file_path: &P) -> String {
    read_to_string(file_path).unwrap()
}
