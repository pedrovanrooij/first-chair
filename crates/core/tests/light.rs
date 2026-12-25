//! When the light should be on.

use first_chair_core::{
    light::{Light, change, wanted},
    reading::Inches,
};

#[test]
fn the_light_is_on_from_the_threshold_up() {
    for (inches, light) in [
        (0.0, Light::Off),
        (2.9, Light::Off),
        (3.0, Light::On),
        (3.1, Light::On),
    ] {
        assert_eq!(
            wanted(Inches::new(inches), Inches::new(3.0)),
            Some(light),
            "{inches} inches"
        );
    }
}

#[test]
fn without_a_usable_reading_the_light_stays_as_it_is() {
    assert_eq!(wanted(None, Inches::new(3.0)), None);
}

#[test]
fn without_a_threshold_the_light_stays_as_it_is() {
    assert_eq!(wanted(Inches::new(20.0), None), None);
}

#[test]
fn a_command_is_needed_only_when_the_light_is_wrong() {
    assert_eq!(change(Light::Off, Some(Light::On)), Some(Light::On));
    assert_eq!(change(Light::On, Some(Light::Off)), Some(Light::Off));
    assert_eq!(change(Light::On, Some(Light::On)), None);
    assert_eq!(change(Light::Off, Some(Light::Off)), None);
    assert_eq!(change(Light::On, None), None);
    assert_eq!(change(Light::Off, None), None);
}
