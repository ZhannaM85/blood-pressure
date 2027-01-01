use super::synth::{
    blank, blur, glare, low_contrast, noise, on_clutter, perspective, rotate, rotate90, speckled,
    ua780, upscale,
};
use super::{ReadError, read_rgba};

fn read(frame: &super::synth::Frame) -> Result<super::MonitorReading, ReadError> {
    read_rgba(frame.width, frame.height, &frame.rgba)
}

fn assert_reading(frame: &super::synth::Frame, systolic: u16, diastolic: u16, pulse: u16) {
    let reading = read(frame).expect("readable monitor");
    assert_eq!(
        (reading.systolic, reading.diastolic, reading.pulse),
        (systolic, diastolic, pulse)
    );
}

#[test]
fn reads_the_reference_ua780_screen() {
    assert_reading(&ua780(97, 52, 86), 97, 52, 86);
}

#[test]
fn reads_three_digit_systolic_and_pulse() {
    assert_reading(&ua780(120, 80, 72), 120, 80, 72);
    assert_reading(&ua780(186, 104, 110), 186, 104, 110);
}

#[test]
fn reads_every_digit_shape() {
    assert_reading(&ua780(108, 65, 49), 108, 65, 49);
    assert_reading(&ua780(237, 91, 58), 237, 91, 58);
}

#[test]
fn reads_a_slightly_tilted_blurred_photo() {
    assert_reading(&blur(&rotate(&ua780(97, 52, 86), 8.0)), 97, 52, 86);
}

#[test]
fn reads_the_reported_94_63_76_screen() {
    assert_reading(&ua780(94, 63, 76), 94, 63, 76);
}

#[test]
fn reads_glare_noise_and_low_contrast() {
    let base = ua780(94, 63, 76);
    assert_reading(&glare(&base), 94, 63, 76);
    assert_reading(&speckled(&base), 94, 63, 76);
    assert_reading(&low_contrast(&base), 94, 63, 76);
}

#[test]
fn reads_perspective_and_background_clutter() {
    let base = ua780(94, 63, 76);
    assert_reading(&perspective(&base), 94, 63, 76);
    assert_reading(&on_clutter(&base), 94, 63, 76);
}

#[test]
fn reads_sideways_and_large_photos() {
    let base = ua780(94, 63, 76);
    assert_reading(&rotate90(&base), 94, 63, 76);
    assert_reading(&upscale(&base, 3), 94, 63, 76);
}

#[test]
fn reads_a_combined_phone_like_shot() {
    let shot = glare(&speckled(&perspective(&on_clutter(&ua780(94, 63, 76)))));
    assert_reading(&shot, 94, 63, 76);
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
