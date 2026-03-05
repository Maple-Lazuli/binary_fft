# Binary FFT

This is a rust application that reads in a file and writes a spectrogram of the contents to a png image file.

Syntax:

```shell
binary_fft [OPTIONS] <input> <output>
```

| Flag / Option       | Parameter    | Default   | Description |
|--------------------|-------------|----------|-------------|
| `<input>`           | —           | —        | Path to the binary file to analyze (e.g., `backup.tar.gz`) |
| `<output>`          | —           | —        | Path to the output PNG image |
| `-w, --window`      | `<size>`    | 1024     | FFT window size in bytes. Determines frequency resolution. |
| `-p, --hop`         | `<size>`    | window/2 | Hop size — how much the window slides each step. |
| `--max-width`       | `<size>`    | 3000     | Maximum width of the output image in pixels (prevents huge images). |
| `--chunk-size`      | `<size>`    | 4096     | Number of bytes read from disk at a time (controls memory usage). |

## Example of Spectrograms

The image below is of a tape archive file (tar), showing a lack of compression and encoded data:

![tar](./imgs/tar_spec.png)

The second image below is the same tar file, but is compressed using gzip. The spectrogram shows much more entropy.

![gzip](./imgs/gz_spec.png)

This final image below is a spectrogram from a pdf. The spectrogram shows a high entropy binary file that uniformity seen in the gzip file.

![pdf](./imgs/pdf_spec.png)

