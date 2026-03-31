use std::fmt::Display;
use std::io::{self, Write};

pub struct Config {
    pub epsilon: f64,
    pub n_start: u64,
    pub frame_delay_ms: u64,
}

pub fn read_config() -> io::Result<Config> {
    let epsilon = prompt_with_default("Target error epsilon", 1e-6_f64, validate_epsilon)?;
    let n_start = prompt_with_default("Starting polygon sides", 6_u64, validate_n_start)?;
    let frame_delay_ms = prompt_with_default("Frame delay (ms)", 120_u64, validate_frame_delay)?;

    Ok(Config {
        epsilon,
        n_start,
        frame_delay_ms,
    })
}

fn prompt_with_default<T>(
    label: &str,
    default: T,
    validate: fn(T) -> Result<T, String>,
) -> io::Result<T>
where
    T: Copy + Display + std::str::FromStr,
    <T as std::str::FromStr>::Err: Display,
{
    loop {
        print!("{label} [{default}]: ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return validate(default).map_err(io::Error::other);
        }

        match trimmed.parse::<T>() {
            Ok(value) => match validate(value) {
                Ok(valid) => return Ok(valid),
                Err(msg) => {
                    println!("Invalid value: {msg}");
                }
            },
            Err(err) => {
                println!("Could not parse value: {err}");
            }
        }
    }
}

pub fn validate_epsilon(value: f64) -> Result<f64, String> {
    if !value.is_finite() {
        return Err("epsilon must be finite".to_string());
    }
    if value <= 0.0 {
        return Err("epsilon must be > 0".to_string());
    }
    Ok(value)
}

pub fn validate_n_start(value: u64) -> Result<u64, String> {
    if value < 3 {
        return Err("starting sides must be >= 3".to_string());
    }
    Ok(value)
}

pub fn validate_frame_delay(value: u64) -> Result<u64, String> {
    if value == 0 {
        return Err("frame delay must be > 0".to_string());
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::{validate_epsilon, validate_frame_delay, validate_n_start};

    #[test]
    fn reject_invalid_epsilon() {
        assert!(validate_epsilon(0.0).is_err());
        assert!(validate_epsilon(-1.0).is_err());
        assert!(validate_epsilon(f64::INFINITY).is_err());
        assert!(validate_epsilon(1e-6).is_ok());
    }

    #[test]
    fn reject_invalid_sides() {
        assert!(validate_n_start(0).is_err());
        assert!(validate_n_start(2).is_err());
        assert!(validate_n_start(3).is_ok());
    }

    #[test]
    fn reject_invalid_frame_delay() {
        assert!(validate_frame_delay(0).is_err());
        assert!(validate_frame_delay(1).is_ok());
    }
}
