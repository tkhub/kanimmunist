const LINE_OFFSETS_MM: [f32; 4] = [33.0, 12.0, -12.0, -33.0];
const LINE_WHITE: [u16; 4] = [2000, 2500, 2300, 2000];
const LINE_BLACK: [u16; 4] = [150, 60, 50, 35];
const RUN_POWERS: [f32; 8] = [0.55, 0.625, 0.65, 0.675, 0.7, 0.725, 0.75, 0.725];
const RUN_BRAKES: [f32; 8] = [0.0, 0.0, 0.0, 0.0025, 0.0025, 0.005, 0.0075, 0.05];
const MARKER_MIN_INTERVAL_MM: f32 = 80.0;
const RUN_RPS_TO_LENGTH_GAIN: f32 = (24.5 * 3.14) / 19.0;
const ENCODER_COUNTS_PER_REVOLUTION: f32 = 28.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MarkerEvent {
    Goal,
    Corner,
    Cross,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonEvent {
    Sw1Push,
    Sw2Push,
    Sw1Long,
    Sw2Long,
    BothPush,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SwitchLevel {
    None,
    Sw1,
    Sw2,
    Both,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonSequence {
    Init,
    WaitPush,
    Sw1WaitRelease,
    Sw2WaitRelease,
    Sw1LongWaitRelease,
    Sw2LongWaitRelease,
    BothWaitRelease,
}

pub struct ButtonDetector {
    sequence: ButtonSequence,
    stable: SwitchLevel,
    candidate: SwitchLevel,
    stable_count: u8,
    sw1_hold_count: u16,
    sw2_hold_count: u16,
}

impl ButtonDetector {
    pub const fn new() -> Self {
        Self {
            sequence: ButtonSequence::Init,
            stable: SwitchLevel::None,
            candidate: SwitchLevel::None,
            stable_count: 0,
            sw1_hold_count: 0,
            sw2_hold_count: 0,
        }
    }

    pub fn sample_10ms(&mut self, raw: u16) -> Option<ButtonEvent> {
        let level = match raw {
            0..=2657 => SwitchLevel::Error,
            2659..=2934 => SwitchLevel::Both,
            2936..=3267 => SwitchLevel::Sw1,
            3269..=3709 => SwitchLevel::Sw2,
            _ => SwitchLevel::None,
        };

        if level != self.candidate {
            self.candidate = level;
            self.stable_count = 1;
        } else if self.stable_count < 10 {
            self.stable_count += 1;
        }
        if self.stable_count >= 10 {
            self.stable = self.candidate;
        }

        let sw1_active = matches!(self.stable, SwitchLevel::Sw1 | SwitchLevel::Both);
        let sw2_active = matches!(self.stable, SwitchLevel::Sw2 | SwitchLevel::Both);
        let mut event = None;

        match self.sequence {
            ButtonSequence::Init => self.sequence = ButtonSequence::WaitPush,
            ButtonSequence::WaitPush => {
                if sw1_active {
                    self.sw1_hold_count = 200;
                    self.sequence = ButtonSequence::Sw1WaitRelease;
                } else if sw2_active {
                    self.sw2_hold_count = 200;
                    self.sequence = ButtonSequence::Sw2WaitRelease;
                }
            }
            ButtonSequence::Sw1WaitRelease => {
                if self.sw1_hold_count == 0 {
                    self.sequence = ButtonSequence::Sw1LongWaitRelease;
                    event = Some(ButtonEvent::Sw1Long);
                } else {
                    self.sw1_hold_count -= 1;
                    if !sw1_active {
                        self.sequence = ButtonSequence::WaitPush;
                        event = Some(ButtonEvent::Sw1Push);
                    } else if sw2_active {
                        self.sequence = ButtonSequence::BothWaitRelease;
                        event = Some(ButtonEvent::BothPush);
                    }
                }
            }
            ButtonSequence::Sw2WaitRelease => {
                if self.sw2_hold_count == 0 {
                    self.sequence = ButtonSequence::Sw2LongWaitRelease;
                    event = Some(ButtonEvent::Sw2Long);
                } else {
                    self.sw2_hold_count -= 1;
                    if !sw2_active {
                        self.sequence = ButtonSequence::WaitPush;
                        event = Some(ButtonEvent::Sw2Push);
                    } else if sw1_active {
                        self.sequence = ButtonSequence::BothWaitRelease;
                        event = Some(ButtonEvent::BothPush);
                    }
                }
            }
            ButtonSequence::Sw1LongWaitRelease => {
                if !sw1_active {
                    self.sequence = ButtonSequence::WaitPush;
                }
            }
            ButtonSequence::Sw2LongWaitRelease => {
                if !sw2_active {
                    self.sequence = ButtonSequence::WaitPush;
                }
            }
            ButtonSequence::BothWaitRelease => {
                if !sw1_active && !sw2_active {
                    self.sequence = ButtonSequence::WaitPush;
                }
            }
        }
        event
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MarkerSequence {
    Init,
    WaitMarker,
    WaitPassing,
    WaitMask,
}

pub struct MarkerDetector {
    sequence: MarkerSequence,
    mask_count: u16,
}

impl MarkerDetector {
    pub const fn new() -> Self {
        Self {
            sequence: MarkerSequence::Init,
            mask_count: 0,
        }
    }

    pub fn sample_1ms(
        &mut self,
        marker_flags: u8,
        line_binary: u8,
        mask_time_ms: u16,
    ) -> Option<MarkerEvent> {
        let line_cross = line_binary == 0x09 || line_binary == 0x0f;
        let mut event = None;

        match self.sequence {
            MarkerSequence::Init => self.sequence = MarkerSequence::WaitMarker,
            MarkerSequence::WaitMarker => {
                if line_cross {
                    event = Some(MarkerEvent::Cross);
                    self.sequence = MarkerSequence::WaitMask;
                    self.mask_count = mask_time_ms;
                } else if marker_flags == 0x03 {
                    event = Some(MarkerEvent::Cross);
                    self.sequence = MarkerSequence::WaitPassing;
                } else if marker_flags == 0x02 {
                    event = Some(MarkerEvent::Corner);
                    self.sequence = MarkerSequence::WaitPassing;
                } else if marker_flags == 0x01 {
                    event = Some(MarkerEvent::Goal);
                    self.sequence = MarkerSequence::WaitPassing;
                }
            }
            MarkerSequence::WaitPassing => {
                if marker_flags == 0 && !line_cross {
                    self.sequence = MarkerSequence::WaitMarker;
                }
            }
            MarkerSequence::WaitMask => {
                if self.mask_count == 0 {
                    self.sequence = MarkerSequence::WaitPassing;
                } else {
                    self.mask_count -= 1;
                }
            }
        }
        event
    }
}

pub struct SensorProcessor {
    normalized_line: [f32; 4],
    line_binary: u8,
    marker_flags: u8,
}

impl SensorProcessor {
    pub const fn new() -> Self {
        Self {
            normalized_line: [0.0; 4],
            line_binary: 0,
            marker_flags: 0,
        }
    }

    pub fn update(&mut self, adc1: &[u16; 2], adc2: &[u16; 6]) -> (f32, u8, u8) {
        let raw_line = [adc2[3], adc2[2], adc2[1], adc2[0]];
        let mut position_numerator = 0.0;
        let mut position_denominator = 0.0;
        let mut next_line_binary = 0;

        for index in 0..4 {
            let black = f32::from(LINE_BLACK[index]);
            let gain = 1.0 / (f32::from(LINE_WHITE[index]) - black);
            let measured = (f32::from(raw_line[index]) - black) * gain;
            let measured = measured.clamp(0.0, 1.0);
            self.normalized_line[index] += (measured - self.normalized_line[index]) * 0.7;
            position_numerator += self.normalized_line[index] * LINE_OFFSETS_MM[index];
            position_denominator += self.normalized_line[index];

            let white = u32::from(LINE_WHITE[index] - LINE_BLACK[index]);
            let threshold_high = (white as f32 * 0.35 + black + 0.5) as u16;
            let threshold_low = (white as f32 * 0.25 + black + 0.5) as u16;
            let bit = 1 << (3 - index);
            let was_detected = self.line_binary & bit != 0;
            let detected = if was_detected {
                raw_line[index] >= threshold_low
            } else {
                raw_line[index] > threshold_high
            };
            if detected {
                next_line_binary |= bit;
            }
        }
        self.line_binary = next_line_binary;

        let marker_goal = hysteresis(adc2[4], self.marker_flags & 0x01 != 0, 281, 213);
        let marker_corner = hysteresis(adc1[0], self.marker_flags & 0x02 != 0, 281, 213);
        self.marker_flags = u8::from(marker_goal) | (u8::from(marker_corner) << 1);

        let line_position = if position_denominator < 0.01 {
            0.0
        } else {
            position_numerator / position_denominator
        };
        (line_position, self.line_binary, self.marker_flags)
    }
}

fn hysteresis(raw: u16, was_detected: bool, threshold_high: u16, threshold_low: u16) -> bool {
    if was_detected {
        raw >= threshold_low
    } else {
        raw > threshold_high
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RunSequence {
    Init,
    WaitStart,
    WaitConfig,
    Countdown,
    WaitStartMarker,
    Running,
    PassingMarker,
    Stopping,
    WaitAfterStop,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuzzerCue {
    None,
    Short,
    Medium,
    Long,
}

pub struct AppController {
    sequence: RunSequence,
    parameter_index: usize,
    counter: u16,
    run_length_mm: f32,
    marker_length_mm: f32,
    power: f32,
    brake_gain: f32,
}

impl AppController {
    pub const fn new() -> Self {
        Self {
            sequence: RunSequence::Init,
            parameter_index: 0,
            counter: 0,
            run_length_mm: 0.0,
            marker_length_mm: 0.0,
            power: 0.0,
            brake_gain: 0.0,
        }
    }

    pub fn step_10ms(
        &mut self,
        button_event: Option<ButtonEvent>,
        marker_event: Option<MarkerEvent>,
        line_binary: u8,
        run_length_mm: f32,
    ) -> BuzzerCue {
        self.run_length_mm = run_length_mm;
        let mut cue = BuzzerCue::None;

        match self.sequence {
            RunSequence::Init => {
                self.power = 0.0;
                self.brake_gain = 0.0;
                self.parameter_index = 0;
                self.sequence = RunSequence::WaitStart;
            }
            RunSequence::WaitStart => match button_event {
                Some(ButtonEvent::Sw1Push) => {
                    self.sequence = RunSequence::WaitConfig;
                    cue = BuzzerCue::Short;
                }
                Some(ButtonEvent::Sw2Push) => {
                    self.sequence = RunSequence::Countdown;
                    self.counter = 200;
                    cue = BuzzerCue::Medium;
                }
                _ => {}
            },
            RunSequence::WaitConfig => match button_event {
                Some(ButtonEvent::Sw1Push) => {
                    self.parameter_index = (self.parameter_index + 1) % RUN_POWERS.len();
                    cue = BuzzerCue::Short;
                }
                Some(ButtonEvent::Sw2Push) => {
                    self.sequence = RunSequence::WaitStart;
                    cue = BuzzerCue::Long;
                }
                _ => {}
            },
            RunSequence::Countdown => {
                if self.counter == 0 {
                    self.power = 0.30;
                    self.brake_gain = 0.0;
                    self.sequence = RunSequence::WaitStartMarker;
                    cue = BuzzerCue::Short;
                } else {
                    if self.counter == 100 || self.counter == 50 {
                        cue = BuzzerCue::Short;
                    }
                    self.counter -= 1;
                }
            }
            RunSequence::WaitStartMarker => {
                if marker_event == Some(MarkerEvent::Goal) {
                    self.power = RUN_POWERS[self.parameter_index];
                    self.brake_gain = RUN_BRAKES[self.parameter_index];
                    self.sequence = RunSequence::Running;
                    cue = BuzzerCue::Medium;
                }
            }
            RunSequence::Running => {
                if marker_event == Some(MarkerEvent::Corner) {
                    self.sequence = RunSequence::PassingMarker;
                    self.counter = 50;
                    self.marker_length_mm = self.run_length_mm;
                    cue = BuzzerCue::Short;
                } else if is_cross_marker(marker_event, line_binary) {
                    self.sequence = RunSequence::PassingMarker;
                    self.counter = 50;
                    self.marker_length_mm = self.run_length_mm;
                    cue = BuzzerCue::Medium;
                } else if marker_event == Some(MarkerEvent::Goal) {
                    self.power = 0.2;
                    self.sequence = RunSequence::Stopping;
                    self.counter = 200;
                    self.marker_length_mm = self.run_length_mm;
                    cue = BuzzerCue::Long;
                }
            }
            RunSequence::PassingMarker => {
                if marker_event == Some(MarkerEvent::Corner)
                    || is_cross_marker(marker_event, line_binary)
                {
                    self.marker_length_mm = self.run_length_mm;
                } else if self.marker_length_mm + MARKER_MIN_INTERVAL_MM < self.run_length_mm
                    || self.counter == 0
                {
                    self.sequence = RunSequence::Running;
                } else {
                    self.counter -= 1;
                }
            }
            RunSequence::Stopping => {
                if self.marker_length_mm + MARKER_MIN_INTERVAL_MM < self.run_length_mm
                    || self.counter == 0
                {
                    self.power = 0.0;
                    self.brake_gain = 0.0;
                    self.sequence = RunSequence::WaitAfterStop;
                    self.counter = 500;
                    cue = BuzzerCue::Long;
                } else if marker_event == Some(MarkerEvent::Corner) {
                    self.sequence = RunSequence::Running;
                } else {
                    self.counter -= 1;
                }
            }
            RunSequence::WaitAfterStop => {
                if self.counter == 0 {
                    if self.parameter_index < RUN_POWERS.len() - 1 {
                        self.parameter_index += 1;
                    }
                    self.sequence = RunSequence::Countdown;
                    self.counter = 200;
                    cue = BuzzerCue::Medium;
                } else if button_event == Some(ButtonEvent::Sw2Push) {
                    self.sequence = RunSequence::Init;
                    cue = BuzzerCue::Short;
                } else if marker_event == Some(MarkerEvent::Corner) {
                    self.sequence = RunSequence::Running;
                } else {
                    self.counter -= 1;
                }
            }
        }
        cue
    }

    pub fn drive_command(&self) -> (f32, f32) {
        (self.power, self.brake_gain)
    }

    pub fn state_id(&self) -> u8 {
        match self.sequence {
            RunSequence::Init => 0,
            RunSequence::WaitStart => 1,
            RunSequence::WaitConfig => 2,
            RunSequence::Countdown => 3,
            RunSequence::WaitStartMarker => 4,
            RunSequence::Running => 6,
            RunSequence::PassingMarker => 5,
            RunSequence::Stopping => 7,
            RunSequence::WaitAfterStop => 8,
        }
    }
}

fn is_cross_marker(event: Option<MarkerEvent>, line_binary: u8) -> bool {
    event == Some(MarkerEvent::Cross)
        || matches!(line_binary, 0x09 | 0x0f | 0x0b | 0x0d | 0x0a | 0x05)
}

pub struct LineController {
    last_position: f32,
    last_derivative: f32,
}

impl LineController {
    pub const fn new() -> Self {
        Self {
            last_position: 0.0,
            last_derivative: 0.0,
        }
    }

    pub fn output(&mut self, position: f32, power: f32, brake_gain: f32) -> (f32, f32) {
        let derivative = position - self.last_position;
        let steering =
            position * 0.0375 + derivative * 0.525 + (derivative - self.last_derivative) * 0.075;
        self.last_derivative = derivative;
        self.last_position = position;

        if power > -0.05 && power < 0.05 {
            return (0.0, 0.0);
        }

        let acceleration = power - (brake_gain * position).abs();
        (acceleration - steering, acceleration + steering)
    }
}

pub fn update_run_length(total_left_counts: i32, total_right_counts: i32) -> f32 {
    let left_revolutions = total_left_counts as f32 / ENCODER_COUNTS_PER_REVOLUTION;
    let right_revolutions = total_right_counts as f32 / ENCODER_COUNTS_PER_REVOLUTION;
    (left_revolutions + right_revolutions) * RUN_RPS_TO_LENGTH_GAIN / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensor_processing_keeps_c_channel_order_and_flags() {
        let mut sensors = SensorProcessor::new();
        let adc1 = [400, 0];
        let adc2 = [35, 50, 60, 2000, 60, 4000];

        let (position, line_binary, marker_flags) = sensors.update(&adc1, &adc2);

        assert_eq!(line_binary, 0x08);
        assert_eq!(marker_flags, 0x02);
        assert!((position - 33.0).abs() < 0.01);
    }

    #[test]
    fn marker_inputs_map_to_reversed_physical_sides() {
        let mut sensors = SensorProcessor::new();
        let adc1 = [0, 0];
        let adc2 = [35, 50, 60, 2000, 400, 4000];

        let (_, _, marker_flags) = sensors.update(&adc1, &adc2);

        assert_eq!(marker_flags, 0x01);
    }

    #[test]
    fn switch_press_emits_only_after_debounce_and_release() {
        let mut buttons = ButtonDetector::new();
        let mut event = None;
        for _ in 0..12 {
            event = buttons.sample_10ms(3415);
        }
        for _ in 0..10 {
            event = buttons.sample_10ms(4000);
        }

        assert_eq!(event, Some(ButtonEvent::Sw2Push));
    }

    #[test]
    fn app_starts_with_low_marker_approach_then_selected_run_power() {
        let mut app = AppController::new();
        app.step_10ms(None, None, 0, 0.0);
        app.step_10ms(Some(ButtonEvent::Sw2Push), None, 0, 0.0);
        for _ in 0..201 {
            app.step_10ms(None, None, 0, 0.0);
        }
        assert!((app.drive_command().0 - 0.30).abs() < 0.001);

        app.step_10ms(None, Some(MarkerEvent::Goal), 0, 0.0);
        assert!((app.drive_command().0 - RUN_POWERS[0]).abs() < 0.001);
    }
}
