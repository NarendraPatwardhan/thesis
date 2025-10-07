import sys


def levenshtein_distance_clearer(s1, s2):
    if len(s1) < len(s2):
        s1, s2 = s2, s1  # Ensure s1 is the longer string

    previous_row = list(range(len(s2) + 1))

    for i, c1 in enumerate(s1, 1):
        current_row = [i]
        for j, c2 in enumerate(s2, 1):
            deletions = previous_row[j] + 1
            insertions = current_row[j - 1] + 1
            substitutions = previous_row[j - 1] + (c1 != c2)
            current_row.append(min(insertions, deletions, substitutions))
        previous_row = current_row

    return previous_row[-1]


if __name__ == "__main__":
    if len(sys.argv) < 3:
        print("Usage: uv run lev.py <string1> <string2>")
        sys.exit(1)

    s1, s2 = sys.argv[1], sys.argv[2]
    result = levenshtein_distance_clearer(s1, s2)
    print(f"Obtained value: {result}")
