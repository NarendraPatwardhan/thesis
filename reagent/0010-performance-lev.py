import csv
import json
import os
import subprocess
from typing import List, Optional

import matplotlib.pyplot as plt
import numpy as np
import pandas as pd
import seaborn as sns

# --- Configuration ---
HYPERFINE_RUNS = 50
RESULTS_DIR = "results"
PLOTS_DIR = "plots"
PERFORMANCE_DIR = "001-performance"
PYTHON_SCRIPT_PATH = os.path.join(PERFORMANCE_DIR, "lev.py")

# Rust project configuration
RUST_PROJECT_DIR = PERFORMANCE_DIR
RUST_TARGET_DIR = os.path.join(RUST_PROJECT_DIR, "target/release")
WASM_HOST_PATH = os.path.join(RUST_TARGET_DIR, "run")
WASM_WAT_PATH = os.path.join(RUST_PROJECT_DIR, "lev.wat")

# Docker configuration
DOCKERFILE_PATH = os.path.join(PERFORMANCE_DIR, "Dockerfile.lev")
DOCKER_IMAGE_NAME = "lev-py"

# Generate logarithmically spaced input sizes for a better view of scaling
INPUT_SIZES = np.logspace(np.log10(10), np.log10(1000), num=6, dtype=int).tolist()
# Generate string pairs based on these sizes
STRING_PAIRS = [("a" * size, "b" * size) for size in INPUT_SIZES]


def setup_environment():
    """Create results and plots directories and check for prerequisites."""
    os.makedirs(RESULTS_DIR, exist_ok=True)
    os.makedirs(PLOTS_DIR, exist_ok=True)
    try:
        subprocess.run(["hyperfine", "--version"], check=True, capture_output=True)
    except (FileNotFoundError, subprocess.CalledProcessError):
        print("✗ Error: 'hyperfine' command not found.")
        print("  Please install it to continue.")
        exit(1)
    print("✓ Environment setup complete.")


def build_docker_image():
    """Builds the Docker image for the Python agent."""
    print(f"Building Docker image '{DOCKER_IMAGE_NAME}'...")
    try:
        subprocess.run(
            [
                "docker",
                "build",
                "-t",
                DOCKER_IMAGE_NAME,
                "-f",
                DOCKERFILE_PATH,
                PERFORMANCE_DIR,
            ],
            check=True,
            capture_output=True,
            text=True,
        )
        print("✓ Docker image built successfully.")
    except subprocess.CalledProcessError as e:
        print(f"✗ Docker build failed:\n{e.stderr}")
        exit(1)


def build_rust_binary():
    """Checks for the Wasm host binary and builds it if not found."""
    print("Checking for Wasm host binary...")
    if not os.path.exists(WASM_HOST_PATH):
        print(f"  Binary not found at '{WASM_HOST_PATH}'. Building...")
        try:
            # Using capture_output=True to keep the console clean on success
            subprocess.run(
                ["cargo", "build", "--release"],
                cwd=RUST_PROJECT_DIR,  # Run in the Rust project directory
                check=True,
                capture_output=True,
                text=True,
            )
            print("✓ Rust binary built successfully.")
        except subprocess.CalledProcessError as e:
            print(f"✗ Rust build failed:\n{e.stderr}")
            exit(1)
    else:
        print("✓ Wasm host binary found.")


def get_peak_memory_kb(command: List[str]) -> Optional[int]:
    """Runs a command once with GNU time to get its peak memory usage."""
    gnu_time_command = ["/usr/bin/time", "-f", "%M"] + command
    try:
        proc = subprocess.run(
            gnu_time_command, check=True, capture_output=True, text=True
        )
        return int(proc.stderr.strip())
    except (FileNotFoundError, subprocess.CalledProcessError, ValueError) as e:
        print(f"✗ Could not get memory for command: {' '.join(command)}\n  Error: {e}")
        return None


def get_execution_times_ms_with_hyperfine(command: str) -> Optional[List[float]]:
    """Runs a command with hyperfine and returns a list of individual run times in ms."""
    temp_json_path = "temp_hyperfine_results.json"
    hyperfine_command = [
        "hyperfine",
        "--runs",
        str(HYPERFINE_RUNS),
        "--warmup",
        "3",
        "--export-json",
        temp_json_path,
        command,
    ]
    try:
        subprocess.run(hyperfine_command, check=True, capture_output=True, text=True)
        with open(temp_json_path, "r") as f:
            results = json.load(f)
        os.remove(temp_json_path)
        times_ms = [t * 1000 for t in results["results"][0]["times"]]
        return times_ms
    except (
        FileNotFoundError,
        subprocess.CalledProcessError,
        json.JSONDecodeError,
        IndexError,
    ) as e:
        print(f"✗ Hyperfine failed for command: {command}")
        if isinstance(e, subprocess.CalledProcessError):
            print(f"  Hyperfine stderr:\n{e.stderr}")
        else:
            print(f"  Error: {e}")

        if os.path.exists(temp_json_path):
            os.remove(temp_json_path)
        return None


def run_benchmarks(data_writer):
    """Runs all benchmarks using the hybrid approach."""
    frameworks = {
        "Python": f"uv run python {PYTHON_SCRIPT_PATH}",
        "Our Framework": f"{WASM_HOST_PATH} {WASM_WAT_PATH}",
        "Docker (Python)": f"docker run --rm {DOCKER_IMAGE_NAME}",
    }

    for name, base_command_str in frameworks.items():
        print(f"\n--- Benchmarking {name} ---")
        for s1, s2 in STRING_PAIRS:
            input_len = len(s1)
            print(f"  Running with strings of length {input_len}...")

            command_with_args_list = base_command_str.split() + [s1, s2]
            # Quote arguments for shell robustness, passed as a single string to hyperfine
            command_with_args_str = f'{base_command_str} "{s1}" "{s2}"'

            memory_kb = get_peak_memory_kb(command_with_args_list)
            if memory_kb is None:
                continue

            times_ms = get_execution_times_ms_with_hyperfine(command_with_args_str)
            if times_ms is None:
                continue

            for i, time_val in enumerate(times_ms):
                data_writer.writerow(
                    {
                        "framework": name,
                        "run": i + 1,
                        "input_size": input_len,
                        "time_ms": time_val,
                        "memory_kb": memory_kb,
                    }
                )


def generate_plots(data_path: str):
    """
    Generates a publication-quality combined box plot with perfectly aligned trend lines.
    """
    print("\n--- Generating Combined Performance Plot ---")
    try:
        df = pd.read_csv(data_path)
    except FileNotFoundError:
        print(f"✗ Data file not found at {data_path}")
        return

    # --- 1. Data Transformation ---
    # Rename for professional plotting
    # Make sure this replacement happens before creating the categorical type
    df["framework"] = df["framework"].replace({"Our Framework": "Wasm"})
    df["framework"] = df["framework"].replace({"Wasm": "Our Framework"})

    framework_order = ["Python", "Docker (Python)", "Our Framework"]

    # Ensure the dataframe's 'framework' column is a categorical type with the correct order
    df["framework"] = pd.Categorical(
        df["framework"], categories=framework_order, ordered=True
    )
    df.sort_values("framework", inplace=True)

    # Calculate overall median memory for the legend
    overall_median_memory = (
        df.groupby("framework", observed=False)["memory_kb"]
        .median()
        .reindex(framework_order)
    )

    # Create the detailed labels for the legend
    new_labels = {
        framework: f"{framework} (Mem: {(mem / 1024.0):.2f} MB)"
        for framework, mem in overall_median_memory.items()
    }
    df["plot_label"] = df["framework"].map(new_labels)
    ordered_plot_labels = [new_labels[f] for f in framework_order]

    df["time_us"] = df["time_ms"] * 1000

    # --- 2. Plotting ---
    sns.set_theme(style="whitegrid", palette="muted")
    _, ax = plt.subplots(figsize=(16, 9))  # Use a wider aspect ratio

    # Create the box plot - this is the foundation
    sns.boxplot(
        data=df,
        x="input_size",
        y="time_us",
        hue="plot_label",
        hue_order=ordered_plot_labels,
        ax=ax,
        showfliers=False,
        whis=[5, 95],
        linewidth=1.5,
        width=0.6,
    )

    # --- 3. Manually Overlaying the Trend Lines ---
    x_ticks_positions = np.arange(len(df["input_size"].unique()))
    hues = ordered_plot_labels
    num_hues = len(hues)
    box_group_width = 0.6  # Match the new width
    box_width = box_group_width / num_hues
    offsets = np.linspace(
        -box_group_width / 2 + box_width / 2,
        box_group_width / 2 - box_width / 2,
        num_hues,
    )
    palette = sns.color_palette("muted", n_colors=num_hues)

    for i, hue in enumerate(hues):
        hue_df = df[df["plot_label"] == hue]
        medians = hue_df.groupby("input_size")["time_us"].median()
        x_coords = x_ticks_positions + offsets[i]
        ax.plot(
            x_coords,
            medians.values,
            marker="o",
            linestyle="-",
            color=palette[i],
            zorder=10,
        )

    # --- 4. Formatting and Final Touches ---
    ax.set_yscale("log")
    ax.set_title(
        "Performance on Levenshtein Distance Computation",
        fontsize=20,
        weight="bold",
        pad=20,
    )
    ax.set_xlabel("Input String Length", fontsize=16, labelpad=15)
    ax.set_ylabel("Execution Time (µs, log scale)", fontsize=16, labelpad=15)
    ax.tick_params(axis="both", which="major", labelsize=12)

    handles, labels = ax.get_legend_handles_labels()
    ax.legend(
        handles=handles,
        labels=labels,
        title="Framework & Median Peak Memory",
        title_fontsize="14",
        fontsize="12",
        loc="center right",
        frameon=True,
        edgecolor="black",
    )

    plt.tight_layout()  # Revert to simple tight_layout
    plot_path_combined = os.path.join(PLOTS_DIR, "compute_performance_combined.png")
    plt.savefig(plot_path_combined, dpi=300)  # Revert to simple savefig
    print(f"✓ Saved combined performance plot to {plot_path_combined}")
    plt.close()


def main():
    """Main function to run the experiment."""
    setup_environment()
    build_docker_image()
    build_rust_binary()

    csv_path = os.path.join(RESULTS_DIR, "compute_performance_data.csv")

    with open(csv_path, "w", newline="") as f:
        fieldnames = ["framework", "run", "input_size", "time_ms", "memory_kb"]
        writer = csv.DictWriter(f, fieldnames=fieldnames)
        writer.writeheader()
        run_benchmarks(writer)

    print(f"\n✓ Benchmark data saved to {csv_path}")

    generate_plots(csv_path)


if __name__ == "__main__":
    main()
