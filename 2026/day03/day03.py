import marimo

__generated_with = "0.26.0"
app = marimo.App(width="medium")


@app.cell
def _():
    import marimo as mo
    import numpy as np
    from scipy import signal
    import matplotlib.pyplot as plt
    import pytest

    return np, plt, pytest, signal


@app.function
def str2mtx(s: str):
    return [[1 if c == '#' else 0 for c in list(line)] for line in s.splitlines()]


@app.function
def make_kernel(size: int, offset=0):
    k = [[0 for j in range(size)] for i in range(size)]

    k[0][offset] = 1
    k[offset][size-1] = 1
    k[size-1-offset][0] = 1
    k[size-1][size-1-offset] = 1
    return k


@app.cell
def _(plt):
    plt.matshow(make_kernel(5, offset=3))


@app.cell
def _(np, signal):
    def count_squares_pt1_convolve(mtx):
        count = 0
        N = len(mtx)
        for i in range(1,N):
            feature_map = signal.convolve2d(mtx, make_kernel(i+1), mode="same")
            count += (feature_map == 4).sum()
        return count

    def count_squares_pt1_mask(mtx):
        mtx = np.asarray(mtx, dtype=bool)
        N = mtx.shape[0]

        count = 0

        for size in range(2, N + 1):
            p = N - size + 1

            for offset in range(1):
                a = mtx[:p, offset:offset+p]
                b = mtx[offset:offset+p, size-1:size-1+p]
                c = mtx[size-1-offset:size-1-offset+p, :p]
                d = mtx[size-1:size-1+p, size-1-offset:size-1-offset+p]

                matches = a & b
                matches &= c
                matches &= d

                count += np.count_nonzero(matches)

        return count

    return count_squares_pt1_convolve, count_squares_pt1_mask


@app.cell
def _(count_squares_pt1_convolve, count_squares_pt1_mask, pytest):
    @pytest.mark.parametrize(("count"), [count_squares_pt1_convolve, count_squares_pt1_mask])
    def test_pt1_examples(count):
        e = '''#...#
    .....
    .....
    .....
    #...#
    '''
        assert 1 == count(str2mtx(e))

        e = '''.#..#
    .....
    .....
    .#..#
    .....
    '''
        assert 1 == count(str2mtx(e))

        e = '''#.###
    .##.#
    ##.##
    .#.#.
    .##.#
    '''
        assert 1 == count(str2mtx(e))


        e = '''#.#.#
    .....
    #.#.#
    .....
    #.#.#
    '''
        assert 5 == count(str2mtx(e))

        e = '''#####
    #####
    #####
    #####
    #####
    '''
        assert 30 == count(str2mtx(e))

    return


@app.cell
def _(np, signal):
    def count_squares_pt2_convolve(mtx):
        count = 0
        N = len(mtx)
        for i in range(1,N):
            for j in range(i):
                feature_map = signal.convolve2d(mtx, make_kernel(i+1, offset=j), mode="same")
                count += (feature_map == 4).sum()
        return count

    def count_squares_pt2_mask(mtx):
        mtx = np.asarray(mtx, dtype=bool)
        N = mtx.shape[0]

        count = 0

        for size in range(2, N + 1):
            p = N - size + 1

            for offset in range(size - 1):
                a = mtx[:p, offset:offset+p]
                b = mtx[offset:offset+p, size-1:size-1+p]
                c = mtx[size-1-offset:size-1-offset+p, :p]
                d = mtx[size-1:size-1+p, size-1-offset:size-1-offset+p]

                matches = a & b
                matches &= c
                matches &= d

                count += np.count_nonzero(matches)

        return count

    return count_squares_pt2_convolve, count_squares_pt2_mask


@app.cell
def _(count_squares_pt2_convolve, count_squares_pt2_mask, pytest):
    @pytest.mark.parametrize(("count"), [count_squares_pt2_convolve, count_squares_pt2_mask])
    def test_pt2_examples(count):
        e = '''#...#
    .....
    .....
    .....
    #...#
    '''
        assert 1 == count(str2mtx(e))

        e = '''.#...
    ....#
    .....
    #....
    ...#.
    '''
        assert 1 == count(str2mtx(e))

        e = '''..#..
    .....
    #...#
    .....
    ..#..
    '''
        assert 1 == count(str2mtx(e))


        e = '''..#....
    ....#..
    .#....#
    ...#...
    #....#.
    ..#....
    ....#..
    '''
        assert 6 == count(str2mtx(e))

        e = '''#######
    #######
    #######
    #######
    #######
    #######
    #######
    '''
        assert 196 == count(str2mtx(e))

    return


@app.cell
def _(count_squares_pt1_mask, count_squares_pt2_mask, plt):
    with open("input.txt", 'r') as file:
        file_content = file.read()

    mtx = str2mtx(file_content)
    plt.matshow(mtx)

    # Convolve works, but takes 15 seconds...
    # count_squares_pt1 = count_squares_pt1_convolve
    count_squares_pt1 = count_squares_pt1_mask

    # convolve one took more than 20 minutes, I gave up waiting for it to complete...
    count_squares_pt2 = count_squares_pt2_mask


    print("pt1: {}".format(count_squares_pt1(mtx)))
    print("pt2: {}".format(count_squares_pt2(mtx)))


if __name__ == "__main__":
    app.run()
