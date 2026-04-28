import io

from utils import create_example

from tfrecord import TFRecordReader, TFRecordWriter
from tfrecord.proto import Example


def encode_and_decode(filepath_or_buffer):
    expected = []
    with TFRecordWriter(filepath_or_buffer) as writer:
        for i in range(10):
            example = create_example(i)
            expected.append(example)
            writer.write(example.SerializeToString())

    with TFRecordReader(filepath_or_buffer) as reader:
        for actual_example_bytes, expected_example in zip(reader, expected):
            actual_example = Example()
            actual_example.ParseFromString(actual_example_bytes)
            actual_int64 = actual_example.features.feature["int_feature"].int64_list.value[0]
            expected_int64 = expected_example.features.feature["int_feature"].int64_list.value[0]
            assert actual_int64 == expected_int64

            actual_float = actual_example.features.feature["float_feature"].float_list.value[0]
            expected_float = expected_example.features.feature["float_feature"].float_list.value[0]
            assert actual_float == expected_float

            actual_str = (
                actual_example.features.feature["bytes_feature"].bytes_list.value[0].decode('utf-8')
            )
            expected_str = (
                expected_example.features.feature["bytes_feature"]
                .bytes_list.value[0]
                .decode('utf-8')
            )
            assert actual_str == expected_str


def test_encoding_and_decoding_with_buffer():
    with io.BytesIO() as buffer:
        encode_and_decode(buffer)


def test_encoding_and_decoding_with_filepath(tmp_path):
    encode_and_decode((tmp_path / 'data.tfrecords').as_posix())
