use std::path::PathBuf;
use std::os::unix::io::RawFd;

/// A ioctl to set the baud rate of a serial port.
///
/// Value taken from random forum because there is no public documentation.
/// * https://fpc-pascal.freepascal.narkive.com/oI4b0CM2/non-standard-baud-rates-in-os-x-iossiospeed-ioctl
/// * https://github.com/dcuddeback/serial-rs/issues/37
const IOCTL_IOSSIOSPEED: u64 = 0x80045402;

/// Set the baud rate of a serial port using the IOSSIOSPEED ioctl.
///
/// The speed set this way applied to the input and the output speed.
///
/// According to some source, the speed set this way is *not* reported back in the `termios` struct by `tcgetattr`,
/// but according to other sources it *is*.
/// Even the two examples from Apple below contradict each-other on this point.
///
/// Testing seems to suggest that the value *is* reported correctly by `tcgetattr`.
/// So to avoid synchronization problems with other FDs for the same serial port we trust `tcgetattr`.
/// https://github.com/de-vri-es/serial2-rs/issues/38#issuecomment-2182531900
///
/// This is Apple, so there is no public documentation (why would you?).
/// This is the best I could find:
/// * https://opensource.apple.com/source/IOSerialFamily/IOSerialFamily-91/tests/IOSerialTestLib.c.auto.html
/// * https://developer.apple.com/library/archive/samplecode/SerialPortSample/Listings/SerialPortSample_SerialPortSample_c.html
pub fn ioctl_iossiospeed(fd: RawFd, baud_rate: libc::speed_t) -> Result<(), std::io::Error> {
	unsafe {
		super::check(libc::ioctl(fd, IOCTL_IOSSIOSPEED, &baud_rate))?;
		Ok(())
	}
}

/// The standard baud rates that can be set with `cfsetispeed` / `cfsetospeed` on Apple platforms.
///
/// On Apple platforms, the `B*` constants are equal to the baud rate they represent.
const STANDARD_BAUD_RATES: &[libc::speed_t] = &[
	libc::B50,
	libc::B75,
	libc::B110,
	libc::B134,
	libc::B150,
	libc::B200,
	libc::B300,
	libc::B600,
	libc::B1200,
	libc::B1800,
	libc::B2400,
	libc::B4800,
	libc::B7200,
	libc::B9600,
	libc::B14400,
	libc::B19200,
	libc::B28800,
	libc::B38400,
	libc::B57600,
	libc::B76800,
	libc::B115200,
	libc::B230400,
];

/// Check if we need the `IOSSIOSPEED` ioctl to apply the given input and output speed.
///
/// If both speeds are standard baud rates (even if they are different),
/// they can be applied with a regular `tcsetattr` call and the ioctl is not needed.
/// This also avoids the ioctl on devices that do not support it, such as pseudo terminals.
///
/// Otherwise, the speeds must be equal, since the `IOSSIOSPEED` ioctl sets both the input and output speed.
pub fn needs_iossiospeed(input_speed: libc::speed_t, output_speed: libc::speed_t) -> std::io::Result<bool> {
	if STANDARD_BAUD_RATES.contains(&input_speed) && STANDARD_BAUD_RATES.contains(&output_speed) {
		Ok(false)
	} else if input_speed != output_speed {
		Err(std::io::Error::new(
			std::io::ErrorKind::InvalidInput,
			"input and output baud rate must be the same when using a non-standard baud rate",
		))
	} else {
		Ok(true)
	}
}

pub fn enumerate() -> std::io::Result<Vec<PathBuf>> {
	use std::os::unix::ffi::OsStrExt;
	use std::os::unix::fs::FileTypeExt;

	let serial_ports = std::fs::read_dir("/dev")?
		.filter_map(|entry| {
			let entry = entry.ok()?;
			let kind = entry.metadata().ok()?.file_type();
			if kind.is_char_device() && is_tty_name(entry.file_name().as_bytes()) {
				Some(entry.path())
			} else {
				None
			}
		})
		.collect();
	Ok(serial_ports)
}

fn is_tty_name(name: &[u8]) -> bool {
	// Sigh, closed source doesn't have to mean undocumented.
	// Anyway:
	// https://stackoverflow.com/questions/14074413/serial-port-names-on-mac-os-x
	// https://learn.adafruit.com/ftdi-friend/com-slash-serial-port-name
	name.starts_with(b"tty.") || name.starts_with(b"cu.")
}

#[cfg(test)]
mod tests {
	use super::needs_iossiospeed;
	use assert2::assert;

	#[test]
	fn standard_baud_rates_do_not_need_iossiospeed() {
		assert!(let Ok(false) = needs_iossiospeed(9600, 9600));
		assert!(let Ok(false) = needs_iossiospeed(115200, 115200));
		assert!(let Ok(false) = needs_iossiospeed(230400, 230400));
		assert!(let Ok(false) = needs_iossiospeed(9600, 115200));
	}

	#[test]
	fn same_non_standard_baud_rates_need_iossiospeed() {
		assert!(let Ok(true) = needs_iossiospeed(250000, 250000));
		assert!(let Ok(true) = needs_iossiospeed(1_000_000, 1_000_000));
	}

	#[test]
	fn different_non_standard_baud_rates_are_rejected() {
		assert!(let Err(e) = needs_iossiospeed(250000, 500000));
		assert!(e.kind() == std::io::ErrorKind::InvalidInput);
		assert!(let Err(e) = needs_iossiospeed(9600, 250000));
		assert!(e.kind() == std::io::ErrorKind::InvalidInput);
		assert!(let Err(e) = needs_iossiospeed(250000, 9600));
		assert!(e.kind() == std::io::ErrorKind::InvalidInput);
	}
}
