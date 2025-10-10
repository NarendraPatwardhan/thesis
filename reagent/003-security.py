import json
import os

import matplotlib.pyplot as plt
import numpy as np


def create_security_analysis_plot():
    """
    Reads syscall data and access permissions to generate a refined radar plot
    visualizing the attack surface of three execution methodologies.
    """
    # Define paths and constants
    data_dir = "./003-security"
    plots_dir = "./plots"
    syscalls_path = os.path.join(data_dir, "linux-syscalls.json")
    access_path = os.path.join(data_dir, "access.json")
    output_path = os.path.join(plots_dir, "security-analysis.png")

    category_names = [
        "File System",
        "Process Mgmt",
        "Memory Mgmt",
        "Networking",
        "IPC",
        "System & Kernel",
    ]
    num_categories = len(category_names)

    # Ensure the output directory exists
    os.makedirs(plots_dir, exist_ok=True)

    print("Loading data...")
    # Load the JSON data
    with open(syscalls_path, "r") as f:
        syscalls_data = json.load(f)
    with open(access_path, "r") as f:
        access_data = json.load(f)

    # 1. Count total number of syscalls per category
    print("Processing syscall categories...")
    total_counts_per_category = [0] * num_categories
    syscall_to_categories_map = {}
    for syscall in syscalls_data:
        syscall_to_categories_map[syscall["number"]] = syscall["categories"]
        for cat_id in syscall["categories"]:
            if 0 <= cat_id < num_categories:
                total_counts_per_category[cat_id] += 1

    # 2. Count accessible syscalls for each method and category
    print("Analyzing access permissions...")
    accessible_counts = {
        "python": [0] * num_categories,
        "docker": [0] * num_categories,
        "ours": [0] * num_categories,
    }

    for access_entry in access_data:
        methods = {
            "python": access_entry["python"],
            "docker": access_entry["docker"],
            "ours": access_entry["ours"],
        }
        for syscall_num in access_entry["range"]:
            categories = syscall_to_categories_map.get(syscall_num, [])
            for cat_id in categories:
                if 0 <= cat_id < num_categories:
                    for method_name, has_access in methods.items():
                        if has_access:
                            accessible_counts[method_name][cat_id] += 1

    # Calculate proportions (attack surface exposure)
    proportions = {}
    for method, counts in accessible_counts.items():
        proportions[method] = [
            count / total if total > 0 else 0
            for count, total in zip(counts, total_counts_per_category)
        ]

    # 3. Create the radar plot
    print("Generating refined radar plot...")
    labels = [
        f"{name}\n(N={count})"
        for name, count in zip(category_names, total_counts_per_category)
    ]

    # Set up angles for the radar chart axes
    angles = np.linspace(0, 2 * np.pi, num_categories, endpoint=False).tolist()
    angles += angles[:1]  # Close the loop

    # Plotting
    _, ax = plt.subplots(figsize=(12, 12), subplot_kw=dict(polar=True))
    plt.style.use("seaborn-v0_8-whitegrid")

    # --- NEW: Lighter, web-friendly color palette ---
    colors = {
        "python": "#F9E79F",  # Lighter, softer Yellow
        "docker": "#85C1E9",  # Lighter, softer Blue
        "ours": "#BB8FCE",  # Lighter, softer Violet
    }

    # Plot data for each method
    method_info = {
        "Python (Native)": (proportions["python"], colors["python"]),
        "Python (Docker)": (proportions["docker"], colors["docker"]),
        "WASM (Ours)": (proportions["ours"], colors["ours"]),
    }

    for label, (data, color) in method_info.items():
        plot_data = data + data[:1]  # Close the loop
        ax.plot(angles, plot_data, color=color, linewidth=2.5, label=label)
        # Increased alpha slightly for better visibility with lighter colors
        ax.fill(angles, plot_data, color=color, alpha=0.35)

    # Formatting the plot
    ax.set_ylim(0, 1.0)
    ax.set_thetagrids(np.degrees(angles[:-1]), labels)
    ax.tick_params(axis="x", which="major", pad=25, labelsize=12)  # Added labelsize
    ax.set_rlabel_position(0)
    ax.set_yticks([0.25, 0.5, 0.75, 1.0])
    ax.set_yticklabels(["25%", "50%", "75%", "100%"], color="gray", size=12)
    ax.set_theta_offset(np.pi / 2)
    ax.set_theta_direction(-1)

    plt.title(
        "Syscall Attack Surface Analysis by Execution Environment", size=20, y=1.12
    )
    plt.legend(loc="upper right", fontsize=12)

    # Save the plot
    plt.savefig(output_path, dpi=300, bbox_inches="tight")
    print(f"Plot successfully saved to {output_path}")


if __name__ == "__main__":
    create_security_analysis_plot()
