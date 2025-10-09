use tokio_serial::SerialPortBuilderExt;

#[tokio::main]
async fn main() -> tokio_serial::Result<()> {
    let mut port = tokio_serial::new("/dev/ttyACM0", 9600).open_native_async()?;

    port.writable().await?;
    port.try_write(b"DO1 1\n")?;

    port.writable().await?;
    port.try_write(b"*IDN?\n")?;

    let buf = &mut [0; 1];
    let mut str_buf = String::new();

    println!("Reading...");

    let mut bad_read_counter =0;
    while buf != b"\n" {
        match port.readable().await {
            Ok(_) => (),
            Err(e) => {
                eprintln!("Error: {}", e);
            }
        };
        match port.try_read(buf) {
            Ok(n)  => str_buf.push_str(std::str::from_utf8(&buf[..n]).unwrap()),
            Err(_) => bad_read_counter += 1,
        }
    }
    println!("Read: {}", str_buf);
    println!("Bad reads: {}", bad_read_counter);  // Returns an easy 70k+ bad reads when querying
    // the identity of the device... Useful?
    
    Ok(())
}
