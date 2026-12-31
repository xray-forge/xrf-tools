# xrf-sound

Ogg/Vorbis, WAV and FLAC sounds: headers, comments and decoded audio. It decodes through symphonia, and does not play or
encode sounds.

| Type              | Does                                                                  |
| ----------------- | --------------------------------------------------------------------- |
| `VorbisFile`      | Reads an Ogg/Vorbis sound's headers and length; rewrites its comments |
| `VorbisDecoder`   | Decodes a sound's audio, seeking to the frame                         |
| `LosslessDecoder` | Decodes a WAV or a FLAC the same way                                  |
| `SoundSource`     | Opens any of them by its content                                      |
| `SoundHeader`     | Reads the channels and length of any                                  |

What X-Ray stores in a sound's first comment is [xray-sound](../xray-sound/README.md)'s.

## Read a sound's headers

```rust,no_run
use xrf_sound::SoundHeader;

fn main() -> xrf_error::XrfResult {
  let sound = SoundHeader::read_from_bytes(&xrf_fs::read("shot.ogg")?)?;

  println!("{} channels at {} Hz for {:?}", sound.channels, sound.sample_rate, sound.get_duration());

  Ok(())
}
```

`VorbisFile` reads the comments of an Ogg/Vorbis sound too, and can check its audio:

| Methods                                               | Work performed                                          |
| ----------------------------------------------------- | ------------------------------------------------------- |
| `read_from_path`, `read_from_bytes`                   | Read the headers, length and comments                   |
| `read_comments_from_head`                             | Read the comments from the sound's first pages          |
| `read_strictly_from_path`, `read_strictly_from_bytes` | Also decode the audio stream to detect payload failures |

A header-only read proves that libvorbis would open the headers, not that the audio is valid:

- identification, comment and setup packets of one stream;
- Vorbis version 0, nonzero channels and sample rate;
- block sizes of 64 to 8192 samples, with framing bits set;
- every comment within its packet.

`SoundHeader::read_strictly_from_bytes` decodes the audio of any format, and refuses a WAV or a FLAC that ends before
the length it states.

`samples_count` is `ov_pcm_total`, the granule position of the stream's last page, found from the end of the file
without reading the audio in between.

`rewrite_comments` returns the sound's bytes with its comments edited. Audio packets and their granule positions are
kept; the pages are laid out again.

## Decode a sound

`VorbisDecoder` decodes an in-memory Ogg/Vorbis sound packet by packet. It reads the Ogg pages itself, hands each audio
packet to symphonia's Vorbis codec, and places each packet's first frame as libvorbis does.

```rust,no_run
use xrf_sound::VorbisDecoder;

fn main() -> xrf_error::XrfResult {
  let bytes: Vec<u8> = xrf_fs::read("gamedata/sounds/music/outro.ogg")?;
  let mut decoder = VorbisDecoder::open(bytes.as_slice())?;
  let mut samples: Vec<f32> = Vec::new();

  decoder.seek(48_000)?;

  while let Some(first_frame) = decoder.decode_next(&mut samples)? {
    // A packet may start before the frame sought; drop what comes before it by `first_frame`.
    println!("{} frames from {first_frame}", samples.len() / usize::from(decoder.get_channels()));
  }

  Ok(())
}
```

- `seek` lands on the last page that places a frame at or before the target.
- Decoding stops at `get_samples_count`, trimming the last packet to it.
- A packet the codec refuses as corrupt is skipped; the packets after it wait for the next page's granule position.

`LosslessDecoder` has the same methods for a PCM WAV (16-bit, 24-bit or float) and a FLAC. It refuses one that does not
state its length. `SoundSource` opens a sound as Ogg/Vorbis when `VorbisDecoder::is_ogg` recognizes it, and as WAV or
FLAC otherwise.

The `fixtures` feature exports `VorbisNoiseFixture`, an Ogg/Vorbis noise sound written without an encoder, with short
and long blocks, a packet over three pages and a trimmed last page. `WaveFixture` writes a 16-bit WAV and
`FlacFixture` a 16-bit FLAC.

## Errors

Reads and rewrites wrap file, header and decoding failures in `XrfError::Invalid`, with the file's path when there is
one.

## Checks

Run `cargo test --locked -p xrf-sound` from the repository root.
