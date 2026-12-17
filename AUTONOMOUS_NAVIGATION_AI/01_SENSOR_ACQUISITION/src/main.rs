use sensor_acquisition::{DummyUltrasonicReader, SensorRegistry};

fn main() {
    let module_root =
        std::env::current_dir().unwrap_or_else(|_| std::env::temp_dir().join("sensor_acquisition"));

    let registry = match SensorRegistry::load(&module_root) {
        Ok(registry) => registry,
        Err(error) => {
            eprintln!("Sensor acquisition configuration error: {error}");
            std::process::exit(1);
        }
    };

    let mut reader = DummyUltrasonicReader::new();
    println!(
        "active_profile={} sensor_count={} units={}",
        registry.active_profile_name(),
        registry.active_profile().sensor_count,
        registry.measurement_units()
    );

    for sensor_id in &registry.active_profile().sensor_ids {
        let reading = reader.reading(sensor_id, 1.0, registry.measurement_units());
        println!(
            "{} seq={} valid={} value={} {}",
            reading.sensor_id,
            reading.sequence_number,
            reading.valid,
            reading.value,
            reading.physical_units
        );
    }
}
