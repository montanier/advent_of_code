import sys

cycle_nb = 0
register_value = 1
value_op = None

signal_strength = 0

for line in open(sys.argv[1], 'r').readlines():
    line = line.rstrip()

    if line == "noop":
        cycle_to_process = 1
        value_op = None
    elif "addx" in line:
        cycle_to_process = 2
        _, val = line.split(" ")
        value_op = int(val)

    while cycle_to_process > 0:
        # begining of cycle
        cycle_nb += 1

        # during cycle
        if (cycle_nb - 20) % 40 == 0:
            signal_strength += cycle_nb * register_value

        # end of cycle
        cycle_to_process -= 1
        if cycle_to_process == 0 and value_op is not None:
            register_value += value_op

print(signal_strength)
