from utils import create_example

import tensorflow as tf
from tfrecord import TFRecordReader, TFRecordWriter
from tfrecord.proto import Example


def test_tensorflow_decode(tmp_path):
    tfrecords_file = (tmp_path / 'data.tfrecords').as_posix()
    expected = []
    with TFRecordWriter(tfrecords_file) as writer:
        for i in range(10):
            example = create_example(i)
            expected.append(example)
            writer.write(example.SerializeToString())

    dataset = tf.data.TFRecordDataset(tfrecords_file).map(
        lambda example: tf.io.parse_single_example(
            example,
            {
                "int_feature": tf.io.FixedLenFeature([], tf.int64),
                "float_feature": tf.io.FixedLenFeature([], tf.float32),
                "bytes_feature": tf.io.FixedLenFeature([], tf.string),
            },
        )
    )

    for actual_example, expected_example in zip(dataset, expected):
        actual_int64 = actual_example["int_feature"].numpy()
        expected_int64 = expected_example.features.feature["int_feature"].int64_list.value[0]
        assert actual_int64 == expected_int64

        actual_float = actual_example["float_feature"].numpy()
        expected_float = expected_example.features.feature["float_feature"].float_list.value[0]
        assert actual_float == expected_float

        actual_str = actual_example["bytes_feature"].numpy().decode('utf-8')
        expected_str = (
            expected_example.features.feature["bytes_feature"].bytes_list.value[0].decode('utf-8')
        )
        assert actual_str == expected_str


def test_tensorflow_encode(tmp_path):
    tfrecords_file = (tmp_path / 'data.tfrecords').as_posix()
    expected = []
    with tf.io.TFRecordWriter(tfrecords_file) as writer:
        for i in range(10):
            example = create_example(i)
            expected.append(example)
            writer.write(example.SerializeToString())

    with TFRecordReader(tfrecords_file) as reader:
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
