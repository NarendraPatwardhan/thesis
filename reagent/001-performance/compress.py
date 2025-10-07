# File: lzw_compress.py
import struct
import sys


def lzw_compress(uncompressed_string: str) -> list[int]:
    """
    Compresses a string using the LZW algorithm.
    The output is a list of integer codes.
    """
    # Convert string to bytes for unambiguous processing
    data = uncompressed_string.encode("utf-8")

    # 1. Initialize the dictionary with all single-byte values.
    # The dictionary maps byte sequences to integer codes.
    dict_size = 256
    dictionary = {bytes([i]): i for i in range(dict_size)}

    w = b""
    result = []

    # 2. Iterate through the input data
    for byte in data:
        c = bytes([byte])
        wc = w + c
        if wc in dictionary:
            # If the new sequence is in the dictionary, extend our current sequence
            w = wc
        else:
            # The new sequence is not in the dictionary.
            # a. Add the code for the last known sequence to our result.
            result.append(dictionary[w])

            # b. Add the new sequence to the dictionary.
            dictionary[wc] = dict_size
            dict_size += 1

            # c. Start a new sequence with the current character.
            w = c

    # 3. Output the code for the last remaining sequence
    if w:
        result.append(dictionary[w])

    return result


if __name__ == "__main__":
    if len(sys.argv) < 2:
        print("Usage: uv run compress.py <string_to_compress>")
        sys.exit(1)

    input_string = sys.argv[1]
    compressed_codes = lzw_compress(input_string)

    print(f"Input: '{input_string}'")
    print(f"Compressed Codes: {compressed_codes}")

    # Pack the integer codes into a raw byte stream (16-bit little-endian)
    # This is what our host function will actually place in memory.
    byte_stream = b"".join(struct.pack("<H", code) for code in compressed_codes)
    print(f"Byte Representation: {byte_stream}")
