from tfrecord.proto import Example


def create_example(value: int, size=10) -> Example:
    example = Example()

    example.features.feature["int_feature"].int64_list.value.append(value)
    example.features.feature["float_feature"].float_list.value.append(float(value))
    example.features.feature["bytes_feature"].bytes_list.value.append(str(value).encode('utf-8'))

    return example
