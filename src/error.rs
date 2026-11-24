use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("STL format error: {0}")]
    Stl(String),

    #[error("3MF format error: {0}")]
    ThreeMf(String),

    #[error("Zip archive error: {0}")]
    Zip(#[from] zip::result::ZipError),
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display_and_conversions() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "missing file");
        let err_io: Error = io_err.into();
        assert!(format!("{}", err_io).contains("IO error: missing file"));

        let err_stl = Error::Stl("bad facet".to_string());
        assert_eq!(format!("{}", err_stl), "STL format error: bad facet");

        let err_3mf = Error::ThreeMf("invalid xml".to_string());
        assert_eq!(format!("{}", err_3mf), "3MF format error: invalid xml");

        let zip_err = zip::result::ZipError::FileNotFound;
        let err_zip: Error = zip_err.into();
        assert!(format!("{}", err_zip).contains("Zip archive error:"));
    }
}
