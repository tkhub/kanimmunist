use embassy_stm32::timer::GeneralInstance4Channel;
use crate::motor::Motor;
use crate::encoder::Encoder;

pub struct Wheel<'d, M: GeneralInstance4Channel, E: GeneralInstance4Channel> {
    motor: Motor<'d, M>,
    encoder: Encoder<'d, E>,
}
impl<'d, M: GeneralInstance4Channel, E: GeneralInstance4Channel> Wheel<'d, M, E> {
    pub fn new(motor: Motor<'d, M>, encoder: Encoder<'d, E>) -> Self {
        Self {
            motor,
            encoder,
        }
    }

    pub fn drive(&mut self, power: f32) {
        self.motor.drive(power);
    }
    pub fn stop(&mut self) {
        self.motor.stop();
    }
    pub fn read_delta(&mut self) -> i16 {
        self.encoder.read_delta()
    }
    pub fn count(&self) -> u16 {
        self.encoder.count()
    }
}