//! Optional GPIO output for the ZCL On/Off (0x0006) server cluster.
//!
//! By default (`TG_ACTUATOR_GPIO` unset), ZCL On/Off operates as a pure
//! protocol/software switch on EP1 without driving any physical pin (useful
//! when verifying Zigbee `set_power` end-to-end without an external actuator
//! wired to the C6 sensor node). Set `TG_ACTUATOR_GPIO=<pin>` (and optionally
//! `TG_ACTUATOR_ACTIVE_LOW=1`) at build time to mirror state to a real GPIO.

use esp_idf_svc::sys::*;
use log::{error, info};

const fn parse_opt_u32(s: &str) -> Option<u32> {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let mut val = 0u32;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b < b'0' || b > b'9' {
            return None;
        }
        val = val * 10 + (b - b'0') as u32;
        i += 1;
    }
    Some(val)
}

pub const ACTUATOR_GPIO: Option<u32> = match option_env!("TG_ACTUATOR_GPIO") {
    Some(v) => parse_opt_u32(v),
    None => None,
};

pub const ACTUATOR_ACTIVE_LOW: bool = match option_env!("TG_ACTUATOR_ACTIVE_LOW") {
    Some(v) => matches!(parse_opt_u32(v), Some(n) if n != 0),
    None => false,
};

fn level_for(on: bool) -> u32 {
    if ACTUATOR_ACTIVE_LOW {
        if on { 0 } else { 1 }
    } else if on {
        1
    } else {
        0
    }
}

pub fn init() {
    let Some(gpio) = ACTUATOR_GPIO else {
        info!("On/Off actuator ready: virtual ZCL switch (TG_ACTUATOR_GPIO unset)");
        return;
    };
    let pin = gpio as gpio_num_t;
    unsafe {
        let _ = gpio_set_level(pin, level_for(false));
    }
    let config = gpio_config_t {
        pin_bit_mask: 1u64 << gpio,
        mode: gpio_mode_t_GPIO_MODE_OUTPUT,
        pull_up_en: gpio_pullup_t_GPIO_PULLUP_DISABLE,
        pull_down_en: gpio_pulldown_t_GPIO_PULLDOWN_DISABLE,
        intr_type: gpio_int_type_t_GPIO_INTR_DISABLE,
    };
    let err = unsafe { gpio_config(&config) };
    if err != 0 {
        error!("Actuator: gpio_config(GPIO{gpio}) failed: {err}");
    } else {
        info!(
            "On/Off actuator ready: GPIO{gpio} ({}) state=OFF",
            if ACTUATOR_ACTIVE_LOW { "active-low" } else { "active-high" }
        );
    }
}

pub fn set(on: bool) {
    if let Some(gpio) = ACTUATOR_GPIO {
        let pin = gpio as gpio_num_t;
        let err = unsafe { gpio_set_level(pin, level_for(on)) };
        if err != 0 {
            error!("Actuator: gpio_set_level(GPIO{gpio}) failed: {err}");
        } else {
            info!("Actuator GPIO{gpio} -> {}", if on { "ON" } else { "OFF" });
        }
    } else {
        info!("Actuator (virtual) -> {}", if on { "ON" } else { "OFF" });
    }
}
