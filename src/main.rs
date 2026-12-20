#![no_std]  // micro sin OS
#![no_main] // no se va a usar main
 
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_stm32::Config;
use embassy_stm32::gpio::OutputType;
use embassy_stm32::time::{Hertz, khz};
use embassy_stm32::timer::simple_pwm::{PwmPin, SimplePwm};
use embassy_stm32::usart::{Config as UartConfig, Uart}; //para que no choque con la config del reloj 
use panic_probe as _;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let mut config = Config::default();
{ 
    //config del cristal 
    use embassy_stm32::rcc::*;
    config.rcc.hse = Some(Hse {
    freq: Hertz::mhz(48),
    mode: HseMode::Oscillator,
    });

    config.rcc.csi = true;
    config.rcc.pll1 = Some(Pll {
        source: PllSource::HSE,
        prediv: PllPreDiv::DIV3,
        mul: PllMul::MUL50,
        divp: Some(PllDiv::DIV2),
        divq: None,
        divr: None,

    });
    config.rcc.sys = Sysclk::PLL1_P; // 400 Mhz
    config.rcc.ahb_pre = AHBPrescaler::DIV2; // 200 Mhz
    config.rcc.apb1_pre = APBPrescaler::DIV2; // 100 Mhz
    config.rcc.apb2_pre = APBPrescaler::DIV2; // 100 Mhz
    config.rcc.apb3_pre = APBPrescaler::DIV2; // 100 Mhz
    config.rcc.apb4_pre = APBPrescaler::DIV2; // 100 Mhz
    config.rcc.voltage_scale = VoltageScale::Scale1;
}
//PWM
let p = embassy_stm32::init(config);

let ch1_pin = PwmPin::new_ch1(p.PA0, OutputType::PushPull);
let ch2_pin = PwmPin::new_ch2(p.PA1, OutputType::PushPull);
let ch3_pin = PwmPin::new_ch3(p.PA2, OutputType::PushPull);

let pwm = SimplePwm::new(p.TIM2, Some(ch1_pin), Some(ch2_pin), Some(ch3_pin), None, khz(1), Default::default());

let channels = pwm.split();
let mut red = channels.ch1;
let mut green = channels.ch2;
let mut blue = channels.ch3;

red.enable();
green.enable();
blue.enable();

//UART
let uartconfig = UartConfig::default();
let mut usart = Uart::new_blocking(p.USART3, p.PB11, p.PB10, uartconfig).unwrap();

usart.blocking_write(b"Listo. Comandos: r g  m w o + -\r\n").unwrap();

#[derive(Clone, Copy)] 
enum Color {Red, Green, Blue, Morado, White, Off,}

let mut color = Color::Off;
let mut brillo: u8 = 50; //comienza con brillo en 50%
//led off al inicio, con el anodo comun el duty cycle en max es apagado
let max = red.max_duty_cycle();

red.set_duty_cycle(max);
green.set_duty_cycle(max);
blue.set_duty_cycle(max);

let mut buf = [0u8; 1];  

loop {
    usart.blocking_read(&mut buf).unwrap();

    match buf[0]{
        b'r' => color = Color::Red,
        b'g' => color = Color::Green,
        b'b' => color = Color::Blue,
        b'm' => color = Color::Morado,
        b'w' => color = Color::White,
        b'o' => color = Color::Off,
        b'+' => {
            if brillo<100{
            brillo+=10;
            }
        }
        b'-' => {
            if brillo>0{
            brillo-=10;
            }
        }
        _ => {
            usart.blocking_write(b"Comando no valido\r\n").unwrap();
            continue;
        }
    }

    let (red_on, green_on, blue_on, nombre) = match color {
        Color::Red => (true, false, false,"red"),
        Color::Green => (false, true, false,"green"),
        Color::Blue => (false, false, true,"blue"),
        Color::Morado => (true, false, true,"morado"),
        Color::White => (true, true, true,"white"),
        Color::Off => (false, false, false,"off"),   
};

// duty cycle   
    let duty= 100 - brillo;
    red.set_duty_cycle_percent(if red_on { duty } else { 100 });
    green.set_duty_cycle_percent(if green_on { duty } else { 100 });
    blue.set_duty_cycle_percent(if blue_on { duty } else { 100 });

//mandar por uart
usart.blocking_write(b"Color: ").unwrap();
usart.blocking_write(nombre.as_bytes()).unwrap();
usart.blocking_write(b", Brillo: ").unwrap();

    let textobrillo = match brillo {
        0 => "0%\r\n",
        10 => "10%\r\n",
        20 => "20%\r\n",
        30 => "30%\r\n",
        40 => "40%\r\n",
        50 => "50%\r\n",
        60 => "60%\r\n",
        70 => "70%\r\n",
        80 => "80%\r\n",
        90 => "90%\r\n",
        _ => "100%\r\n",
    };
    usart.blocking_write(textobrillo.as_bytes()).unwrap();
}
}
