import sys

cycle_nb = 0
pixel_pos = -1
register_value = 1
value_op = None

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

        pixel_pos += 1
        if (pixel_pos > 1) and (pixel_pos % 40 == 0):
            print("")
            pixel_pos = 0

        # during cycle
        if register_value - 1 <= pixel_pos <= register_value + 1:
            print("#", end ="")
        else:
            print(".", end="")

        # end of cycle
        cycle_to_process -= 1
        if cycle_to_process == 0 and value_op is not None:
            register_value += value_op

print("")
