use super::synth::{blank, blur, noise, rotate, ua780};
use super::{ReadError, read_rgba};

fn read(frame: &super::synth::Frame) -> Result<super::MonitorReading, ReadError> {
    read_rgba(frame.width, frame.height, &frame.rgba)
}

#[test]
fn reads_the_reference_ua780_screen() {
    let reading = read(&ua780(97, 52, 86)).expect("reference display");
    assert_eq!(reading.systolic, 97);
    assert_eq!(reading.diastolic, 52);
    assert_eq!(reading.pulse, 86);
}

#[test]
fn reads_three_digit_systolic_and_pulse() {
    let reading = read(&ua780(120, 80, 72)).expect("typical reading");
    assert_eq!(reading.systolic, 120);
    assert_eq!(reading.diastolic, 80);
    assert_eq!(reading.pulse, 72);

    let high = read(&ua780(186, 104, 110)).expect("three-digit pulse");
    assert_eq!(high.systolic, 186);
    assert_eq!(high.diastolic, 104);
    assert_eq!(high.pulse, 110);
}

#[test]
fn reads_every_digit_shape() {
    let reading = read(&ua780(108, 65, 49)).expect("digits 0-9");
    assert_eq!(
        (reading.systolic, reading.diastolic, reading.pulse),
        (108, 65, 49)
    );
    let more = read(&ua780(237, 91, 58)).expect("remaining digits");
    assert_eq!((more.systolic, more.diastolic, more.pulse), (237, 91, 58));
}

#[test]
fn reads_a_slightly_tilted_blurred_photo() {
    let frame = blur(&rotate(&ua780(97, 52, 86), 8.0));
    let reading = read(&frame).expect("tilted photo");
    assert_eq!(
        (reading.systolic, reading.diastolic, reading.pulse),
        (97, 52, 86)
    );
}

#[test]
fn rejects_blank_and_noisy_photos() {
    assert_eq!(read(&blank()), Err(ReadError::Unreadable));
    assert_eq!(read(&noise()), Err(ReadError::Unreadable));
    assert_eq!(read_rgba(10, 10, &[0; 400]), Err(ReadError::Unreadable));
}

#[test]
fn rejects_implausible_numbers() {
    assert_eq!(read(&ua780(80, 120, 70)), Err(ReadError::Implausible));
    assert_eq!(read(&ua780(40, 30, 70)), Err(ReadError::Implausible));
    assert_eq!(read(&ua780(120, 80, 10)), Err(ReadError::Implausible));
}
