use embassy_stm32::gpio::{Level, Output};
use embassy_stm32::timer::simple_pwm::SimplePwm;
use embassy_stm32::timer::GeneralInstance4Channel;

pub struct Motor<'d, T: GeneralInstance4Channel> {
    dir: Output<'d>,
    pwm: SimplePwm<'d, T>,
    forward_level: Level,
}
impl <'d, T: GeneralInstance4Channel> Motor<'d, T> {
    pub fn new(dir: Output<'d> , pwm: SimplePwm<'d, T>, forward_level: Level) -> Self {
        Self {
            dir,
            pwm,
            forward_level,
        }
    }
    pub fn enable(&mut self) {
        self.pwm.ch1().enable();
    }
    pub fn disable(&mut self) {
        self.set_power(0.0);
        self.pwm.ch1().disable();
    }
    pub fn stop(&mut self) {
        self.set_power(0.0);
    }
    pub fn forward(&mut self, power: f32) {
        self.dir.set_level(self.forward_level);
        self.set_power(power);
    }
    pub fn backward(&mut self, power: f32) {
        let backward_level = match self.forward_level {
            Level::High => Level::Low,
            Level::Low => Level::High,
        };
        self.dir.set_level(backward_level);
        self.set_power(power);
    }
    pub fn drive(&mut self, power: f32) {
        if power < 0.0 {
            self.backward(power.abs());
        }
        else if 0.0 < power{
            self.forward(power);
        }
        else {
            self.stop();
        }

    }
    fn set_power(&mut self, power: f32) {
        let power = power.clamp(0.0, 1.0);
        let mut ch = self.pwm.ch1();
        let max_duty = ch.max_duty_cycle();
        let duty = (power * max_duty as f32 + 0.5) as u32;
        ch.set_duty_cycle(duty);
    }
}
