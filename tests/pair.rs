#![cfg(unix)]

use assert2::assert;
use serial2::SerialPort;

#[test]
fn open_pair() {
	assert!(let Ok((a, b)) = SerialPort::pair());
	assert!(let Ok(()) = a.write_all(b"Hello!"));
	let mut buffer = [0; 6];
	assert!(let Ok(()) = b.read_exact(&mut buffer));
	assert!(&buffer == b"Hello!");

	assert!(let Ok(()) = b.write_all(b"Goodbye!"));
	let mut buffer = [0; 8];
	assert!(let Ok(()) = a.read_exact(&mut buffer));
	assert!(&buffer == b"Goodbye!");
}

#[test]
fn configure_pair_with_standard_baud_rate() {
	assert!(let Ok((a, _b)) = SerialPort::pair());
	assert!(let Ok(mut settings) = a.get_configuration());
	assert!(let Ok(()) = settings.set_baud_rate(115200));
	assert!(let Ok(()) = a.set_configuration(&settings));
	assert!(let Ok(settings) = a.get_configuration());
	assert!(let Ok(115200) = settings.get_baud_rate());
}
