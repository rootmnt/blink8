use rodio::source::{Source, SquareWave};
use rodio::{DeviceSinkBuilder, DeviceSinkError, MixerDeviceSink, Player};

pub struct Beeper {
    _device: MixerDeviceSink,
    player: Player,
}

impl Beeper {
    pub fn new(tone: f32, volume: f32) -> Result<Self, DeviceSinkError> {
        let device = DeviceSinkBuilder::open_default_sink()?;
        let player = Player::connect_new(device.mixer());
        player.pause();
        player.append(SquareWave::new(tone).amplify(volume));
        Ok(Self {
            _device: device,
            player,
        })
    }

    pub fn set_beeping(&self, on: bool) {
        if on {
            self.player.play();
        } else {
            self.player.pause();
        }
    }
}
