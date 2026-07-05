<!-- CREATE A README FILE FOR ME FOR THIS PROJECT. THIS PROJECT CONTAINS CODE FOR AN ESP32 SENSOR PROJECT USING HC-SR04 AND RUST -->

# ESP32 Sensor Project with HC-SR04

This project is an ESP32-based sensor application that utilizes the HC-SR04 ultrasonic distance sensor. The code is written in Rust, providing a robust and efficient implementation for measuring distances using the sensor.

## Features
- Measures distance using the HC-SR04 ultrasonic sensor.
- Written in Rust for performance and safety.
- Compatible with ESP32 microcontroller.

## Calculation
The distance is calculated using the time taken for the ultrasonic pulse to travel to the object and back. The formula used is:
```
Distance (cm) = (Time (microseconds)) / 58.0
```
Where:
- Time is the duration it takes for the ultrasonic pulse to return to the sensor.


