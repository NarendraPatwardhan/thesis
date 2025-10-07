import csv
import os
import re
import subprocess
from typing import Optional, Tuple

import matplotlib.pyplot as plt
import numpy as np
import pandas as pd
import seaborn as sns
from matplotlib.colors import LogNorm  # Import LogNorm for color scaling

# --- Configuration ---
RESULTS_DIR = "results"
PLOTS_DIR = "plots"
PORTABILITY_DIR = "002-portability"

# System A: Rust Host
RUST_HOST_PATH = os.path.abspath(os.path.join(PORTABILITY_DIR, "target/release/run"))

# System B: Node.js Host
NODE_HOST_PATH = os.path.abspath(os.path.join(PORTABILITY_DIR, "lev.js"))

# --- Test Data Generation (EXPANDED RANGE) ---
# We need a much wider range to see visual differences in time and ratio.
INPUT_SIZES = np.logspace(np.log10(10), np.log10(2500), num=15, dtype=int).tolist()
TEST_CORPUS = [("a" * size, "b" * size) for size in INPUT_SIZES]


# The setup_environment, run_and_measure, and run_experiment functions
# are correct and do not need to be changed.
# Paste them here from the previous version.
def setup_environment():
    """Create results and plots directories and build Rust host if needed."""
    os.makedirs(RESULTS_DIR, exist_ok=True)
    os.makedirs(PLOTS_DIR, exist_ok=True)
    print("✓ Environment setup complete.")

    print("Checking for Rust host binary...")
    if not os.path.exists(RUST_HOST_PATH):
        print(f"  Binary not found at '{RUST_HOST_PATH}'. Building...")
        try:
            subprocess.run(
                ["cargo", "build", "--release"],
                cwd=PORTABILITY_DIR,
                check=True,
                capture_output=True,
                text=True,
            )
            print("✓ Rust binary built successfully.")
        except subprocess.CalledProcessError as e:
            print(f"✗ Rust build failed:\n{e.stderr}")
            exit(1)
    else:
        print("✓ Rust host binary found.")


def run_and_measure(command: list, cwd: str) -> Optional[Tuple[int, float]]:
    """
    Runs a command in a specific directory, captures its output to extract the
    Levenshtein distance, and measures its execution time.
    Returns (distance, time_ms).
    """
    try:
        gnu_time_command = ["/usr/bin/time", "-f", "%e"] + command
        proc = subprocess.run(
            gnu_time_command, check=True, capture_output=True, text=True, cwd=cwd
        )
        execution_time_s = float(proc.stderr.strip())
        output = proc.stdout
        match = re.search(r"Obtained value:\s*(\d+)", output)
        if not match:
            print(
                f"✗ Could not parse distance from output for command: {' '.join(command)}"
            )
            return None
        distance = int(match.group(1))
        return distance, execution_time_s * 1000
    except (FileNotFoundError, subprocess.CalledProcessError, ValueError) as e:
        print(f"✗ Error running command: {' '.join(command)}")
        if isinstance(e, subprocess.CalledProcessError):
            print(f"  Stderr:\n{e.stderr}")
        return None


def run_experiment(data_writer):
    """Runs the portability and determinism experiment."""
    print("\n--- Running Portability & Determinism Experiment ---")
    wat_filename = "lev.wat"

    for i, (s1, s2) in enumerate(TEST_CORPUS):
        print(f"  Running test case {i+1}/{len(TEST_CORPUS)} (Size: {len(s1)})...")

        cmd_a = [RUST_HOST_PATH, wat_filename, s1, s2]
        result_a = run_and_measure(cmd_a, cwd=PORTABILITY_DIR)
        if result_a is None:
            continue
        dist_a, time_a = result_a

        cmd_b = ["node", os.path.basename(NODE_HOST_PATH), s1, s2]
        result_b = run_and_measure(cmd_b, cwd=PORTABILITY_DIR)
        if result_b is None:
            continue
        dist_b, time_b = result_b

        if time_a < 0.01:
            time_a = 0.01

        ratio = time_b / time_a

        data_writer.writerow(
            {
                "input_size": len(s1),
                "dist_a": dist_a,
                "time_a_ms": time_a,
                "dist_b": dist_b,
                "time_b_ms": time_b,
                "speed_ratio": ratio,
            }
        )


def generate_plot(data_path: str):
    """Generates the definitive dual-encoding scatter plot."""
    print("\n--- Generating Final Portability Plot ---")
    try:
        df = pd.read_csv(data_path)
    except FileNotFoundError:
        print(f"✗ Data file not found at {data_path}")
        return

    # --- Data Preparation ---
    df["capped_ratio"] = df["speed_ratio"].clip(lower=1)
    df["log_capped_ratio"] = np.log10(df["capped_ratio"])

    sns.set_theme(style="whitegrid", context="talk")
    fig, ax = plt.subplots(figsize=(14, 12))

    # --- Scatter Plot ---
    norm = LogNorm(vmin=df["time_b_ms"].min(), vmax=df["time_b_ms"].max())

    sns.scatterplot(
        data=df,
        x="dist_a",
        y="dist_b",
        hue="time_b_ms",
        size="log_capped_ratio",
        palette="viridis",
        sizes=(50, 500),
        alpha=0.8,
        edgecolor="black",
        linewidth=1.5,
        ax=ax,
        legend=False,
        norm=norm,
    )

    # --- Diagonal Correctness Line ---
    max_dist = df["dist_a"].max()
    ax.plot(
        [0, max_dist * 1.05],
        [0, max_dist * 1.05],
        "r--",
        linewidth=2.5,
        label="Perfect Agreement (y=x)",
    )

    # --- Formatting ---
    ax.set_title(
        "Portability: Correctness & Performance Comparison",
        fontsize=24,
        weight="bold",
        pad=20,
    )
    ax.set_xlabel(
        "Levenshtein Distance (System A: Rust Host)", fontsize=18, labelpad=15
    )
    ax.set_ylabel(
        "Levenshtein Distance (System B: Node.js Host)", fontsize=18, labelpad=15
    )
    ax.set_aspect("equal", adjustable="box")
    ax.tick_params(axis="both", which="major", labelsize=14)

    # --- Custom Legends & Colorbar ---

    # 1. Color Bar
    sm = plt.cm.ScalarMappable(cmap="viridis", norm=norm)
    sm.set_array([])
    cbar = fig.colorbar(sm, ax=ax, fraction=0.046, pad=0.04)
    cbar.set_label("Node.js Host Execution Time (ms, log scale)", size=16, labelpad=15)

    # 2. Illustrative Size Legend
    legend_ratios = [10, 100, 1000]
    legend_log_ratios = np.log10(legend_ratios)

    min_log_data, max_log_data = (
        df["log_capped_ratio"].min(),
        df["log_capped_ratio"].max(),
    )
    min_size, max_size = 50, 500

    legend_handles = [
        plt.scatter(
            [],
            [],
            s=np.interp(lr, [min_log_data, max_log_data], [min_size, max_size]),
            color="gray",
            edgecolor="black",
            alpha=0.7,
        )
        for lr in legend_log_ratios
    ]
    legend_labels = [f"{ratio}x Speedup" for ratio in legend_ratios]

    legend2 = ax.legend(
        handles=legend_handles,
        labels=legend_labels,
        loc="upper left",
        bbox_to_anchor=(0.02, 0.98),
        title="Relative Performance",
        title_fontsize="16",
        labelspacing=1.5,
        borderpad=1,
        fontsize=14,
    )
    ax.add_artist(legend2)

    # 3. Line Legend
    line_handle = ax.get_lines()[0]
    legend1 = ax.legend(
        handles=[line_handle],
        labels=[line_handle.get_label()],
        loc="lower right",
        fontsize=16,
    )
    ax.add_artist(legend1)

    plt.subplots_adjust(left=0.15, right=0.9, top=0.9, bottom=0.1)

    plot_path = os.path.join(PLOTS_DIR, "portability_dual_encoding_final.png")
    plt.savefig(plot_path, dpi=300)
    print(f"✓ Saved final portability plot to {plot_path}")
    plt.close()


def main():
    """Main function to run the experiment."""
    setup_environment()

    csv_path = os.path.join(RESULTS_DIR, "portability_data.csv")

    with open(csv_path, "w", newline="") as f:
        fieldnames = [
            "input_size",
            "dist_a",
            "time_a_ms",
            "dist_b",
            "time_b_ms",
            "speed_ratio",
        ]
        writer = csv.DictWriter(f, fieldnames=fieldnames)
        writer.writeheader()
        run_experiment(writer)

    print(f"\n✓ Portability data saved to {csv_path}")
    generate_plot(csv_path)


if __name__ == "__main__":
    main()
