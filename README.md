# tfrecord

[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange)](https://www.rust-lang.org/)
[![Python](https://img.shields.io/badge/python-3.9%2B-blue)](https://python.org)
[![License](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](LICENSE)

A **lightweight**, **TensorFlow‑free** implementation of the TFRecord format, written in Rust with Python bindings.  
Read and write TFRecord files as fast as native Rust, while staying fully compatible with the original TensorFlow implementation.

## Features
- 🚀 **No TensorFlow dependency** – Use TFRecord without pulling in the whole TF ecosystem.
- ⚡ **Rust performance** – Native speed for serialisation and I/O.
- 🐍 **Python bindings** – Simple, Pythonic API via `maturin`.
- 🔄 **Full compatibility** – Files written by `tfrecord` can be read by `tf.data.TFRecordDataset` and vice‑versa.
- 📦 **Protobuf support** – Uses `Example` protobuf messages (syntax3) exactly like TensorFlow.

## Installation
### Prerequisites
- Python 3.9 or later
- Rust and Cargo ([install via rustup](https://rustup.rs/))
- `uv` – recommended for Python environment management  
  ```bash
  pip install uv
  ```
- libprotoc 25.3+ version

### Build from source
```bash
# Clone the repository
git clone https://github.com/AlexTheKing/tfrecord.git
cd tfrecord

# Set up a virtual environment with all dependencies
uv sync --dev

# Build the release wheel to target/wheels
uv run maturin build --release
```

The built wheel will be located in `target/wheels/`. Install it with:

```bash
pip install target/wheels/*.whl
```

## Usage
### Write a TFRecord file
```python
from tfrecord import TFRecordWriter
from tfrecord.proto import Example, Features, Feature, Int64List, FloatList, BytesList

# Create an example message
def create_example(value: int) -> Example:
    return Example(
        features=Features(
            feature={
                "int_feature": Feature(int64_list=Int64List(value=[value])),
                "float_feature": Feature(float_list=FloatList(value=[float(value)])),
                "bytes_feature": Feature(bytes_list=BytesList(value=[str(value).encode()])),
            }
        )
    )

# Write 10 examples
with TFRecordWriter("data.tfrecords") as writer:
    for i in range(10):
        example = create_example(i)
        writer.write(example.SerializeToString())
```

### Read a TFRecord file
```python
from tfrecord import TFRecordReader
from tfrecord.proto import Example

with TFRecordReader("data.tfrecords") as reader:
    for raw_bytes in reader:
        example = Example()
        example.ParseFromString(raw_bytes)
        int_val = example.features.feature["int_feature"].int64_list.value[0]
        print(int_val)
```

### Compatibility with TensorFlow
Your `tfrecord` files can be read by TensorFlow's `tf.data.TFRecordDataset` and vice‑versa – no changes needed.

```python
import tensorflow as tf

dataset = tf.data.TFRecordDataset("data.tfrecords")
dataset = dataset.map(lambda x: tf.io.parse_single_example(
    x, {
        "int_feature": tf.io.FixedLenFeature([], tf.int64),
        "float_feature": tf.io.FixedLenFeature([], tf.float32),
        "bytes_feature": tf.io.FixedLenFeature([], tf.string),
    }
))
```

## Development
### Running tests
After cloning and running `uv sync --dev`, build the library in development mode and run pytest:

```bash
uv run maturin develop --uv
uv run pytest tests
```

Tests verify both encoding and decoding, as well as cross‑compatibility with TensorFlow (if installed in the dev environment).

## Acknowledgements
This project re‑implements the TFRecord format without any TensorFlow code. 
The protobuf schema is taken from the original [TensorFlow's repo](https://github.com/tensorflow/tensorflow) and identical to TensorFlow's [tensorflow/core/example/example.proto](https://github.com/tensorflow/tensorflow/tree/master/tensorflow/core/example).