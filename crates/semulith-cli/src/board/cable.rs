//! What is at the USB cable of a Raspberry Pi Pico in `semulith board run` (`MCU-RP2040.4`): nothing, or with `--console=usb` a computer.
//!
//! The computer finds out what the board is, and opens the serial port that many programs have there. The user sees what comes from it, and types
//! into it. Without a computer the user is a terminal at the board's first serial port.
use semulith_board::serial_line::Line;
use semulith_board::usb_host::Computer;

/// What the user sees.
pub fn heard<'a>(computer: Option<&'a Computer>, terminal: &'a Line) -> &'a [u8] {
    match computer {
        Some(computer) => computer.said(),
        None => terminal.heard(),
    }
}

/// How many characters of the user have not left yet.
pub fn waiting(computer: Option<&Computer>, terminal: &Line) -> u64 {
    (terminal.left() + computer.map_or(0, Computer::waiting)) as u64
}

/// How far the computer has come, or that nobody is there and the program wants one: the board shows itself (`is_shown`).
pub fn remark(computer: Option<&Computer>, is_shown: bool) -> Option<String> {
    let Some(computer) = computer else {
        let wants = "the program shows itself at the USB cable, where nobody is: --console=usb puts a computer there";
        return is_shown.then(|| wants.to_owned());
    };
    let what = match (computer.device(), computer.failure()) {
        (_, Some(failure)) => format!("has given the board up: {failure}"),
        (Some(device), None) => {
            let maker = match device.maker.as_str() {
                "" => String::new(),
                maker => format!(" of {maker:?}"),
            };
            let port = if computer.is_open() {
                "and its serial port is open"
            } else {
                "which has no serial port"
            };
            let (name, vendor, product) = (&device.name, device.vendor, device.product);
            format!("found {name:?}{maker} ({vendor:04x}:{product:04x}), {port}")
        }
        (None, None) if is_shown => "is not through with it yet".to_owned(),
        (None, None) => "has found nothing there".to_owned(),
    };
    Some(format!("the computer at the USB cable {what}"))
}
