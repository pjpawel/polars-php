<?php

namespace Tests\Polars;

use Exception;
use PHPUnit\Framework\TestCase;
use Polars\DataFrame;
use Polars\Series;

class SeriesTest extends TestCase
{
    // ==================== Constructor Tests ====================

    public function testConstructWithIntegers(): void
    {
        $s = new Series('numbers', [1, 2, 3, 4, 5]);
        $this->assertInstanceOf(Series::class, $s);
        $this->assertEquals('numbers', $s->name);
        $this->assertEquals(5, $s->len());
    }

    public function testConstructWithFloats(): void
    {
        $s = new Series('decimals', [1.5, 2.5, 3.5]);
        $this->assertInstanceOf(Series::class, $s);
        $this->assertEquals(3, $s->len());
    }

    public function testConstructWithStrings(): void
    {
        $s = new Series('names', ['Alice', 'Bob', 'Charlie']);
        $this->assertInstanceOf(Series::class, $s);
        $this->assertEquals(3, $s->len());
    }

    public function testConstructWithBooleans(): void
    {
        $s = new Series('flags', [true, false, true]);
        $this->assertInstanceOf(Series::class, $s);
        $this->assertEquals(3, $s->len());
    }

    public function testConstructEmpty(): void
    {
        $s = new Series('empty', []);
        $this->assertInstanceOf(Series::class, $s);
        $this->assertEquals(0, $s->len());
        $this->assertTrue($s->isEmpty());
    }

    // ==================== Attribute Tests ====================

    public function testName(): void
    {
        $s = new Series('test_name', [1, 2, 3]);
        $this->assertEquals('test_name', $s->name);
    }

    public function testShape(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $this->assertEquals([5], $s->shape);
    }

    public function testLen(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $this->assertEquals(3, $s->len());
    }

    public function testIsEmpty(): void
    {
        $empty = new Series('empty', []);
        $notEmpty = new Series('x', [1]);

        $this->assertTrue($empty->isEmpty());
        $this->assertFalse($notEmpty->isEmpty());
    }

    public function testCountable(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $this->assertCount(5, $s);
    }

    // ==================== Array Access Tests ====================

    public function testOffsetGet(): void
    {
        $s = new Series('x', [10, 20, 30, 40, 50]);
        $this->assertEquals(10, $s[0]);
        $this->assertEquals(30, $s[2]);
        $this->assertEquals(50, $s[4]);
    }

    public function testOffsetGetNegative(): void
    {
        $s = new Series('x', [10, 20, 30, 40, 50]);
        $this->assertEquals(50, $s[-1]);
        $this->assertEquals(40, $s[-2]);
        $this->assertEquals(10, $s[-5]);
    }

    public function testOffsetExists(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $this->assertTrue(isset($s[0]));
        $this->assertTrue(isset($s[2]));
        $this->assertFalse(isset($s[5]));
    }

    public function testOffsetGetOutOfBounds(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $this->expectException(Exception::class);
        $val = $s[10];
    }

    // ==================== Element Access Tests ====================

    public function testHead(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        $head = $s->head(3);
        $this->assertEquals(3, $head->len());
        $this->assertEquals(1, $head[0]);
        $this->assertEquals(3, $head[2]);
    }

    public function testTail(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        $tail = $s->tail(3);
        $this->assertEquals(3, $tail->len());
        $this->assertEquals(8, $tail[0]);
        $this->assertEquals(10, $tail[2]);
    }

    public function testItem(): void
    {
        $s = new Series('x', [42]);
        $this->assertEquals(42, $s->item());
    }

    public function testItemException(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $this->expectException(Exception::class);
        $s->item();
    }

    public function testFirst(): void
    {
        $s = new Series('x', [10, 20, 30]);
        $this->assertEquals(10, $s->first());
    }

    public function testLast(): void
    {
        $s = new Series('x', [10, 20, 30]);
        $this->assertEquals(30, $s->last());
    }

    public function testSlice(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $sliced = $s->slice(1, 3);
        $this->assertEquals(3, $sliced->len());
        $this->assertEquals(2, $sliced[0]);
        $this->assertEquals(4, $sliced[2]);
    }

    // ==================== Aggregation Tests ====================

    public function testSum(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $this->assertEquals(15, $s->sum());
    }

    public function testMean(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $this->assertEquals(3.0, $s->mean());
    }

    public function testMedian(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $this->assertEquals(3.0, $s->median());
    }

    public function testMin(): void
    {
        $s = new Series('x', [5, 2, 8, 1, 9]);
        $this->assertEquals(1, $s->min());
    }

    public function testMax(): void
    {
        $s = new Series('x', [5, 2, 8, 1, 9]);
        $this->assertEquals(9, $s->max());
    }

    public function testStd(): void
    {
        $s = new Series('x', [2, 4, 4, 4, 5, 5, 7, 9]);
        $std = $s->std(0); // population std
        $this->assertEqualsWithDelta(2.0, $std, 0.001);
    }

    public function testVariance(): void
    {
        $s = new Series('x', [2, 4, 4, 4, 5, 5, 7, 9]);
        $var = $s->variance(0); // population variance
        $this->assertEqualsWithDelta(4.0, $var, 0.001);
    }

    public function testProduct(): void
    {
        $s = new Series('x', [1, 2, 3, 4]);
        $this->assertEquals(24, $s->product());
    }

    public function testCountNonNull(): void
    {
        $s = new Series('x', [1, 2, null, 4, null]);
        $this->assertEquals(3, $s->countNonNull());
    }

    public function testNullCount(): void
    {
        $s = new Series('x', [1, 2, null, 4, null]);
        $this->assertEquals(2, $s->nullCount());
    }

    public function testNUnique(): void
    {
        $s = new Series('x', [1, 2, 2, 3, 3, 3]);
        $this->assertEquals(3, $s->nUnique());
    }

    public function testArgMax(): void
    {
        $s = new Series('x', [5, 2, 8, 1, 9]);
        $this->assertEquals(4, $s->argMax());
    }

    public function testArgMaxEmpty(): void
    {
        $s = new Series('x', []);
        $this->assertNull($s->argMax());
    }

    public function testArgMin(): void
    {
        $s = new Series('x', [5, 2, 8, 1, 9]);
        $this->assertEquals(3, $s->argMin());
    }

    public function testArgMinEmpty(): void
    {
        $s = new Series('x', []);
        $this->assertNull($s->argMin());
    }

    public function testImplode(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $result = $s->implode();
        $this->assertInstanceOf(Series::class, $result);
        $this->assertEquals(1, $result->len());
    }

    public function testMode(): void
    {
        $s = new Series('x', [1, 1, 2, 2, 2, 3]);
        $result = $s->mode();
        $this->assertInstanceOf(Series::class, $result);
        $this->assertEquals(1, $result->len());
        $this->assertEquals(2, $result[0]);
    }

    public function testQuantile(): void
    {
        $s = new Series('x', [1.0, 2.0, 3.0, 4.0, 5.0]);
        $result = $s->quantile(0.5);
        $this->assertEqualsWithDelta(3.0, $result, 0.001);
    }

    public function testQuantileWithMethod(): void
    {
        $s = new Series('x', [1.0, 2.0, 3.0, 4.0]);
        $lower = $s->quantile(0.5, 'lower');
        $higher = $s->quantile(0.5, 'higher');
        $this->assertEquals(2.0, $lower);
        $this->assertEquals(3.0, $higher);
    }

    public function testNanMax(): void
    {
        $s = new Series('x', [1.0, 2.0, NAN, 4.0]);
        $result = $s->nanMax();
        $this->assertNan($result);

        $s2 = new Series('x', [1.0, 2.0, 4.0]);
        $this->assertEquals(4.0, $s2->nanMax());
    }

    public function testNanMin(): void
    {
        $s = new Series('x', [1.0, NAN, 3.0, 4.0]);
        $result = $s->nanMin();
        $this->assertNan($result);

        $s2 = new Series('x', [1.0, 2.0, 4.0]);
        $this->assertEquals(1.0, $s2->nanMin());
    }

    public function testMaxBy(): void
    {
        $values = new Series('values', [10, 20, 30, 40, 50]);
        $keys = new Series('keys', [3, 1, 5, 2, 4]);
        $this->assertEquals(30, $values->maxBy($keys));
    }

    public function testMinBy(): void
    {
        $values = new Series('values', [10, 20, 30, 40, 50]);
        $keys = new Series('keys', [3, 1, 5, 2, 4]);
        $this->assertEquals(20, $values->minBy($keys));
    }

    // ==================== Boolean Operations Tests ====================

    public function testIsNull(): void
    {
        $s = new Series('x', [1, null, 3]);
        $result = $s->isNull();
        $this->assertInstanceOf(Series::class, $result);
        $this->assertFalse($result[0]);
        $this->assertTrue($result[1]);
        $this->assertFalse($result[2]);
    }

    public function testIsNotNull(): void
    {
        $s = new Series('x', [1, null, 3]);
        $result = $s->isNotNull();
        $this->assertTrue($result[0]);
        $this->assertFalse($result[1]);
        $this->assertTrue($result[2]);
    }

    public function testAny(): void
    {
        $allFalse = new Series('x', [false, false, false]);
        $someTrueArr = new Series('x', [false, true, false]);

        $this->assertFalse($allFalse->any());
        $this->assertTrue($someTrueArr->any());
    }

    public function testAll(): void
    {
        $allTrue = new Series('x', [true, true, true]);
        $someFalse = new Series('x', [true, false, true]);

        $this->assertTrue($allTrue->all());
        $this->assertFalse($someFalse->all());
    }

    // ==================== Descriptive Tests ====================

    public function testChunkLengths(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $this->assertEquals([5], $s->chunkLengths());
    }

    public function testNChunks(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $this->assertEquals(1, $s->nChunks());
    }

    public function testEstimatedSize(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $this->assertGreaterThan(0, $s->estimatedSize());
    }

    public function testHasNulls(): void
    {
        $this->assertTrue((new Series('x', [1, null, 3]))->hasNulls());
        $this->assertFalse((new Series('x', [1, 2, 3]))->hasNulls());
    }

    public function testHasValidity(): void
    {
        $this->assertTrue((new Series('x', [1, null, 3]))->hasValidity());
        $this->assertFalse((new Series('x', [1, 2, 3]))->hasValidity());
    }

    public function testIsDuplicated(): void
    {
        $s = new Series('x', [1, 2, 2, 3]);
        $result = $s->isDuplicated()->toArray();
        $this->assertEquals([false, true, true, false], $result);
    }

    public function testIsUnique(): void
    {
        $s = new Series('x', [1, 2, 2, 3]);
        $result = $s->isUnique()->toArray();
        $this->assertEquals([true, false, false, true], $result);
    }

    public function testIsFirstDistinct(): void
    {
        $s = new Series('x', [1, 2, 2, 3]);
        $result = $s->isFirstDistinct()->toArray();
        $this->assertEquals([true, true, false, true], $result);
    }

    public function testIsLastDistinct(): void
    {
        $s = new Series('x', [1, 2, 2, 3]);
        $result = $s->isLastDistinct()->toArray();
        $this->assertEquals([true, false, true, true], $result);
    }

    public function testIsFinite(): void
    {
        $s = new Series('x', [1.0, INF, -INF, NAN]);
        $this->assertEquals([true, false, false, false], $s->isFinite()->toArray());
    }

    public function testIsInfinite(): void
    {
        $s = new Series('x', [1.0, INF, -INF, NAN]);
        $this->assertEquals([false, true, true, false], $s->isInfinite()->toArray());
    }

    public function testIsSorted(): void
    {
        $this->assertTrue((new Series('x', [1, 2, 3]))->isSorted());
        $this->assertTrue((new Series('x', [1, 1, 2]))->isSorted());
        $this->assertFalse((new Series('x', [3, 2, 1]))->isSorted());
        $this->assertTrue((new Series('x', [3, 2, 1]))->isSorted(descending: true));
        $this->assertFalse((new Series('x', [1, 2, 3]))->isSorted(descending: true));
    }

    public function testIsInWithArray(): void
    {
        $s = new Series('x', [1, 2, 3, 4]);
        $result = $s->isIn([2, 4])->toArray();
        $this->assertEquals([false, true, false, true], $result);
    }

    public function testIsInWithSeries(): void
    {
        $s = new Series('x', [1, 2, 3, 4]);
        $other = new Series('y', [2, 4]);
        $result = $s->isIn($other)->toArray();
        $this->assertEquals([false, true, false, true], $result);
    }

    public function testIsInNullsEqual(): void
    {
        $s = new Series('x', [1, null]);
        $this->assertEquals([false, false], $s->isIn([null])->toArray());
        $this->assertEquals([false, true], $s->isIn([null], nullsEqual: true)->toArray());
    }

    public function testLowerBound(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $this->assertEquals(PHP_INT_MIN, $s->lowerBound());
    }

    public function testUpperBound(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $this->assertEquals(PHP_INT_MAX, $s->upperBound());
    }

    public function testUniqueCounts(): void
    {
        $s = new Series('x', [1, 2, 2, 3, 3, 3]);
        $result = $s->uniqueCounts();
        $this->assertInstanceOf(Series::class, $result);
        $this->assertEquals([1, 2, 3], $result->toArray());
    }

    public function testValueCounts(): void
    {
        $s = new Series('x', [1, 2, 2, 3, 3, 3]);
        $df = $s->valueCounts(sort: true);
        $this->assertInstanceOf(DataFrame::class, $df);
        $this->assertEquals(['x', 'count'], $df->columnNames());
        $this->assertEquals([3, 2, 1], $df->column('x')->toArray());
        $this->assertEquals([3, 2, 1], $df->column('count')->toArray());
    }

    public function testValueCountsNormalize(): void
    {
        $s = new Series('x', [1, 2, 2, 3, 3, 3]);
        $df = $s->valueCounts(sort: true, normalize: true);
        $counts = $df->column('count')->toArray();
        $this->assertEqualsWithDelta([0.5, 1 / 3, 1 / 6], $counts, 1e-9);
    }

    public function testDescribeNumeric(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $df = $s->describe();
        $this->assertInstanceOf(DataFrame::class, $df);
        $this->assertEquals(['statistic', 'x'], $df->columnNames());
        $this->assertEquals(
            ['count', 'null_count', 'mean', 'std', 'min', '25%', '50%', '75%', 'max'],
            $df->column('statistic')->toArray()
        );
        $values = $df->column('x')->toArray();
        $this->assertEqualsWithDelta(
            [5.0, 0.0, 3.0, 1.5811388300841898, 1.0, 2.0, 3.0, 4.0, 5.0],
            $values,
            1e-9
        );
    }

    public function testDescribeStrings(): void
    {
        $s = new Series('x', ['a', 'b', 'a']);
        $df = $s->describe();
        $this->assertEquals(['statistic', 'x'], $df->columnNames());
        $this->assertEquals(['count', 'null_count', 'min', 'max'], $df->column('statistic')->toArray());
        $this->assertEquals(['3', '0', 'a', 'b'], $df->column('x')->toArray());
    }

    // ==================== Comparison Tests ====================

    public function testEq(): void
    {
        $s = new Series('x', [1, 2, 3, 2, 1]);
        $result = $s->eq(2);
        $this->assertFalse($result[0]);
        $this->assertTrue($result[1]);
        $this->assertFalse($result[2]);
        $this->assertTrue($result[3]);
    }

    public function testNe(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $result = $s->ne(2);
        $this->assertTrue($result[0]);
        $this->assertFalse($result[1]);
        $this->assertTrue($result[2]);
    }

    public function testGt(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $result = $s->gt(3);
        $this->assertFalse($result[0]);
        $this->assertFalse($result[2]);
        $this->assertTrue($result[3]);
        $this->assertTrue($result[4]);
    }

    public function testGe(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $result = $s->ge(3);
        $this->assertFalse($result[0]);
        $this->assertTrue($result[2]);
        $this->assertTrue($result[3]);
    }

    public function testLt(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $result = $s->lt(3);
        $this->assertTrue($result[0]);
        $this->assertTrue($result[1]);
        $this->assertFalse($result[2]);
    }

    public function testLe(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $result = $s->le(3);
        $this->assertTrue($result[0]);
        $this->assertTrue($result[2]);
        $this->assertFalse($result[3]);
    }

    // ==================== Data Manipulation Tests ====================

    public function testSort(): void
    {
        $s = new Series('x', [3, 1, 4, 1, 5, 9, 2, 6]);
        $sorted = $s->sort();
        $this->assertEquals(1, $sorted[0]);
        $this->assertEquals(1, $sorted[1]);
        $this->assertEquals(2, $sorted[2]);
        $this->assertEquals(9, $sorted[-1]);
    }

    public function testSortDescending(): void
    {
        $s = new Series('x', [3, 1, 4, 1, 5]);
        $sorted = $s->sort(descending: true);
        $this->assertEquals(5, $sorted[0]);
        $this->assertEquals(1, $sorted[-1]);
    }

    public function testReverse(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $reversed = $s->reverse();
        $this->assertEquals(5, $reversed[0]);
        $this->assertEquals(4, $reversed[1]);
        $this->assertEquals(1, $reversed[4]);
    }

    public function testUnique(): void
    {
        $s = new Series('x', [1, 2, 2, 3, 3, 3]);
        $unique = $s->unique();
        $this->assertEquals(3, $unique->len());
    }

    public function testDropNulls(): void
    {
        $s = new Series('x', [1, null, 2, null, 3]);
        $dropped = $s->dropNulls();
        $this->assertEquals(3, $dropped->len());
        $this->assertEquals(1, $dropped[0]);
        $this->assertEquals(2, $dropped[1]);
        $this->assertEquals(3, $dropped[2]);
    }

    // ==================== Utility Tests ====================

    public function testToArray(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $arr = $s->toArray();
        $this->assertIsArray($arr);
        $this->assertEquals([1, 2, 3], $arr);
    }

    public function testRename(): void
    {
        $s = new Series('old', [1, 2, 3]);
        $renamed = $s->rename('new');
        $this->assertEquals('new', $renamed->name);
        $this->assertEquals('old', $s->name); // original unchanged
    }

    public function testAlias(): void
    {
        $s = new Series('original', [1, 2, 3]);
        $aliased = $s->alias('aliased');
        $this->assertEquals('aliased', $aliased->name);
    }

    public function testCopy(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $copy = $s->copy();
        $this->assertInstanceOf(Series::class, $copy);
        $this->assertEquals($s->len(), $copy->len());
        $this->assertEquals($s[0], $copy[0]);
    }

    public function testCast(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $floats = $s->cast('float64');
        $this->assertInstanceOf(Series::class, $floats);
        $this->assertIsFloat($floats[0]);
    }

    public function testToString(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $str = (string)$s;
        $this->assertIsString($str);
        $this->assertStringContainsString('x', $str);
    }

    // ==================== DataFrame Integration Tests ====================

    public function testDataFrameColumn(): void
    {
        $df = new DataFrame([
            'a' => [1, 2, 3],
            'b' => [4, 5, 6],
        ]);

        $series = $df->column('a');
        $this->assertInstanceOf(Series::class, $series);
        $this->assertEquals('a', $series->name);
        $this->assertEquals(3, $series->len());
        $this->assertEquals(1, $series[0]);
        $this->assertEquals(6, $series->sum());
    }

    public function testDataFrameGetSeries(): void
    {
        $df = new DataFrame([
            'x' => [1, 2],
            'y' => [3, 4],
        ]);

        $seriesArr = $df->getSeries();
        $this->assertIsArray($seriesArr);
        $this->assertCount(2, $seriesArr);
        $this->assertInstanceOf(Series::class, $seriesArr[0]);
        $this->assertInstanceOf(Series::class, $seriesArr[1]);
    }

    // ==================== Modify/Select (in-place) Tests ====================

    public function testAppend(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $s->append(new Series('y', [4, 5]));
        $this->assertEquals([1, 2, 3, 4, 5], $s->toArray());
    }

    public function testExtend(): void
    {
        $s = new Series('x', [1, 2]);
        $s->extend(new Series('y', [3, 4, 5]));
        $this->assertEquals([1, 2, 3, 4, 5], $s->toArray());
    }

    public function testClear(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $s->clear();
        $this->assertEquals(0, $s->len());

        $s2 = new Series('x', [1, 2, 3, 4, 5]);
        $s2->clear(2);
        $this->assertEquals([1, 2], $s2->toArray());
    }

    public function testExtendConstant(): void
    {
        $s = new Series('x', [1, 2]);
        $s->extendConstant(9, 3);
        $this->assertEquals([1, 2, 9, 9, 9], $s->toArray());
    }

    public function testSet(): void
    {
        $s = new Series('x', [1, 2, 3, 4]);
        $s->set(new Series('m', [true, false, true, false]), 0);
        $this->assertEquals([0, 2, 0, 4], $s->toArray());
    }

    public function testScatter(): void
    {
        $s = new Series('x', [1, 2, 3, 4]);
        $s->scatter([0, 2], new Series('v', [100, 300]));
        $this->assertEquals([100, 2, 300, 4], $s->toArray());
    }

    public function testScatterLengthMismatch(): void
    {
        $this->expectException(Exception::class);
        $s = new Series('x', [1, 2, 3]);
        $s->scatter([0, 1], new Series('v', [100]));
    }

    public function testScatterOutOfBounds(): void
    {
        $this->expectException(Exception::class);
        $s = new Series('x', [1, 2, 3]);
        $s->scatter([5], new Series('v', [100]));
    }

    // ==================== Modify/Select Tests ====================

    public function testArgSort(): void
    {
        $s = new Series('x', [3, 1, 4, 1, 5]);
        $this->assertEquals([1, 3, 0, 2, 4], $s->argSort()->toArray());
        $this->assertEquals([4, 2, 0, 1, 3], $s->argSort(descending: true)->toArray());
    }

    public function testTopK(): void
    {
        $s = new Series('x', [3, 1, 4, 1, 5, 9, 2, 6]);
        $this->assertEquals([9, 6, 5], $s->topK(3)->toArray());
    }

    public function testBottomK(): void
    {
        $s = new Series('x', [3, 1, 4, 1, 5, 9, 2, 6]);
        $this->assertEquals([1, 1], $s->bottomK(2)->toArray());
    }

    public function testTopKBy(): void
    {
        $s = new Series('x', [3, 1, 4, 1, 5, 9, 2, 6]);
        $by = new Series('b', [1, 2, 3, 4, 5, 6, 7, 8]);
        // largest x among rows with the 3 largest 'b' values (b = 6, 7, 8 -> x = 9, 2, 6)
        $result = $s->topKBy([$by], 3);
        $this->assertEqualsCanonicalizing([9, 2, 6], $result->toArray());
    }

    public function testBottomKBy(): void
    {
        $s = new Series('x', [3, 1, 4, 1, 5, 9, 2, 6]);
        $by = new Series('b', [1, 2, 3, 4, 5, 6, 7, 8]);
        // smallest x among rows with the 2 smallest 'b' values (b = 1, 2 -> x = 3, 1)
        $result = $s->bottomKBy([$by], 2);
        $this->assertEqualsCanonicalizing([3, 1], $result->toArray());
    }

    public function testCeil(): void
    {
        $s = new Series('x', [1.5, 2.1, -1.5]);
        $this->assertEquals([2.0, 3.0, -1.0], $s->ceil()->toArray());
    }

    public function testFloor(): void
    {
        $s = new Series('x', [1.5, 2.9, -1.5]);
        $this->assertEquals([1.0, 2.0, -2.0], $s->floor()->toArray());
    }

    public function testRound(): void
    {
        $s = new Series('x', [1.44, 1.46, 2.5]);
        $this->assertEqualsWithDelta([1.4, 1.5, 2.5], $s->round(1)->toArray(), 1e-9);
        // halfToEven: 2.5 -> 2, 3.5 -> 4
        $s2 = new Series('x', [2.5, 3.5]);
        $this->assertEqualsWithDelta([2.0, 4.0], $s2->round(0)->toArray(), 1e-9);
        // halfAwayFromZero: 1.5 -> 2, -1.5 -> -2
        $s3 = new Series('x', [1.5, -1.5]);
        $this->assertEqualsWithDelta([2.0, -2.0], $s3->round(0, 'halfAwayFromZero')->toArray(), 1e-9);
    }

    public function testRoundInvalidMode(): void
    {
        $this->expectException(Exception::class);
        (new Series('x', [1.5]))->round(0, 'bogus');
    }

    public function testRoundSigFigs(): void
    {
        $s = new Series('x', [1234.0, 0.001234]);
        $result = $s->roundSigFigs(2)->toArray();
        $this->assertEqualsWithDelta(1200.0, $result[0], 1e-9);
        $this->assertEqualsWithDelta(0.0012, $result[1], 1e-12);
    }

    public function testTruncate(): void
    {
        $s = new Series('x', [1.99, -1.99, 2.5]);
        $this->assertEquals([1.0, -1.0, 2.0], $s->truncate(0)->toArray());
        $this->assertEqualsWithDelta([1.9, -1.9, 2.5], $s->truncate(1)->toArray(), 1e-9);
    }

    public function testClip(): void
    {
        $s = new Series('x', [1, 5, 10]);
        $this->assertEquals([2, 5, 8], $s->clip(2, 8)->toArray());
        $this->assertEquals([2, 5, 10], $s->clip(lowerBound: 2)->toArray());
        $this->assertEquals([1, 5, 8], $s->clip(upperBound: 8)->toArray());
    }

    public function testCut(): void
    {
        $s = new Series('x', [1, 3, 5, 7, 9]);
        $this->assertEquals(
            ['[-inf, 4)', '[-inf, 4)', '[4, 6)', '[6, inf)', '[6, inf)'],
            $s->cut([4.0, 6.0])->toArray()
        );
        $labeled = $s->cut([4.0, 6.0], labels: ['low', 'mid', 'high']);
        $this->assertEquals(['low', 'low', 'mid', 'high', 'high'], $labeled->toArray());
    }

    public function testQcut(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5, 6, 7, 8]);
        $result = $s->qcut([0.5], labels: ['low', 'high'])->toArray();
        $this->assertEquals(['low', 'low', 'low', 'low', 'high', 'high', 'high', 'high'], $result);
    }

    public function testDropNans(): void
    {
        $s = new Series('x', [1.0, NAN, 3.0, NAN, 5.0]);
        $this->assertEquals([1.0, 3.0, 5.0], $s->dropNans()->toArray());
    }

    public function testFillNan(): void
    {
        $s = new Series('x', [1.0, NAN, 3.0]);
        $this->assertEquals([1.0, 0.0, 3.0], $s->fillNan(0.0)->toArray());
    }

    public function testFillNullWithValue(): void
    {
        $s = new Series('x', [1, null, 3, null]);
        $this->assertEquals([1, 0, 3, 0], $s->fillNull(0)->toArray());
    }

    public function testFillNullWithStrategy(): void
    {
        $s = new Series('x', [1, null, null, 4]);
        $this->assertEquals([1, 1, 1, 4], $s->fillNull(strategy: 'forward')->toArray());
        $this->assertEquals([1, 4, 4, 4], $s->fillNull(strategy: 'backward')->toArray());
        $this->assertEquals([1, null, 4, 4], $s->fillNull(strategy: 'backward', limit: 1)->toArray());
        $this->assertEquals([1, 2, 2, 4], $s->fillNull(strategy: 'mean')->toArray());
    }

    public function testFillNullRequiresValueOrStrategy(): void
    {
        $this->expectException(Exception::class);
        (new Series('x', [1, null]))->fillNull();
    }

    public function testFilter(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $mask = new Series('m', [true, false, true, false, true]);
        $this->assertEquals([1, 3, 5], $s->filter($mask)->toArray());
    }

    public function testGather(): void
    {
        $s = new Series('x', [10, 20, 30, 40]);
        $this->assertEquals([30, 10, 40], $s->gather([2, 0, 3])->toArray());
    }

    public function testGatherNullOnOob(): void
    {
        $s = new Series('x', [10, 20, 30]);
        $this->assertEquals([10, null, 30], $s->gather([0, 99, 2], nullOnOob: true)->toArray());
    }

    public function testGatherOutOfBoundsThrows(): void
    {
        $this->expectException(Exception::class);
        (new Series('x', [10, 20, 30]))->gather([5]);
    }

    public function testGatherEvery(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5, 6, 7]);
        $this->assertEquals([1, 3, 5, 7], $s->gatherEvery(2)->toArray());
        $this->assertEquals([2, 4, 6], $s->gatherEvery(2, 1)->toArray());
    }

    public function testInterpolate(): void
    {
        $s = new Series('x', [1.0, null, 3.0, null, 5.0]);
        $this->assertEquals([1.0, 2.0, 3.0, 4.0, 5.0], $s->interpolate()->toArray());
        $this->assertEquals([1.0, 3.0, 3.0, 5.0, 5.0], $s->interpolate('nearest')->toArray());
    }

    public function testInterpolateBy(): void
    {
        $s = new Series('x', [1.0, null, 3.0]);
        $by = new Series('by', [0.0, 1.0, 2.0]);
        $this->assertEquals([1.0, 2.0, 3.0], $s->interpolateBy($by)->toArray());
    }

    public function testLimit(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $this->assertEquals([1, 2, 3], $s->limit(3)->toArray());
        $this->assertEquals([1, 2, 3, 4, 5], $s->limit()->toArray());
    }

    public function testNewFromIndex(): void
    {
        $s = new Series('x', [10, 20, 30]);
        $this->assertEquals([20, 20, 20, 20], $s->newFromIndex(1, 4)->toArray());
    }

    public function testNewFromIndexOutOfBounds(): void
    {
        $this->expectException(Exception::class);
        (new Series('x', [10, 20]))->newFromIndex(5, 2);
    }

    public function testRechunk(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $r = $s->rechunk();
        $this->assertInstanceOf(Series::class, $r);
        $this->assertEquals([1, 2, 3], $r->toArray());

        $s2 = new Series('x', [4, 5, 6]);
        $result = $s2->rechunk(inPlace: true);
        $this->assertNull($result);
        $this->assertEquals([4, 5, 6], $s2->toArray());
    }

    public function testRepeatBy(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $by = new Series('b', [2, 0, 1]);
        $repeated = $s->repeatBy($by);
        $this->assertEquals(3, $repeated->len());
        $this->assertEquals([1, 1, 3], $repeated->explode()->toArray());
    }

    public function testReshape(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5, 6]);
        $flat = $s->reshape([-1]);
        $this->assertEquals([1, 2, 3, 4, 5, 6], $flat->toArray());

        $arr = $s->reshape([2, 3]);
        $this->assertEquals(2, $arr->len());
        $this->assertStringContainsString('array', (string) $arr->dtype);
    }

    public function testRle(): void
    {
        $s = new Series('x', [1, 1, 2, 2, 2, 3]);
        $rle = $s->rle();
        $this->assertEquals(3, $rle->len());
    }

    public function testRleId(): void
    {
        $s = new Series('x', [1, 1, 2, 2, 2, 3]);
        $this->assertEquals([0, 0, 1, 1, 1, 2], $s->rleId()->toArray());
    }

    public function testSample(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        $sampled = $s->sample(n: 4, seed: 42);
        $this->assertEquals(4, $sampled->len());
        // deterministic with the same seed
        $this->assertEquals($sampled->toArray(), $s->sample(n: 4, seed: 42)->toArray());

        $frac = $s->sample(fraction: 0.5, seed: 1);
        $this->assertEquals(5, $frac->len());
    }

    public function testSampleRequiresNOrFraction(): void
    {
        $this->expectException(Exception::class);
        (new Series('x', [1, 2, 3]))->sample();
    }

    public function testShuffle(): void
    {
        $s = new Series('x', [1, 2, 3, 4, 5]);
        $shuffled = $s->shuffle(42);
        $this->assertEquals(5, $shuffled->len());
        $this->assertEqualsCanonicalizing([1, 2, 3, 4, 5], $shuffled->toArray());
        $this->assertEquals($shuffled->toArray(), $s->shuffle(42)->toArray());
    }

    public function testShift(): void
    {
        $s = new Series('x', [1, 2, 3, 4]);
        $this->assertEquals([null, null, 1, 2], $s->shift(2)->toArray());
        $this->assertEquals([2, 3, 4, null], $s->shift(-1)->toArray());
        $this->assertEquals([0, 0, 1, 2], $s->shift(2, 0)->toArray());
    }

    public function testShrinkDtype(): void
    {
        $s = new Series('x', [1, 2, 300]);
        $shrunk = $s->shrinkDtype();
        $this->assertEquals('i32', (string) $shrunk->dtype);
        $this->assertEquals([1, 2, 300], $shrunk->toArray());
    }

    public function testShrinkToFit(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $s->shrinkToFit();
        $this->assertEquals([1, 2, 3], $s->toArray());
    }

    public function testSql(): void
    {
        $s = new Series('x', [3, 1, 4, 1, 5]);
        $df = $s->sql('SELECT x, x * 10 AS x10 FROM self WHERE x > 1 ORDER BY x');
        $this->assertInstanceOf(DataFrame::class, $df);
        $this->assertEquals(['x', 'x10'], $df->columns);
        $this->assertEquals(3, $df->height());
    }

    public function testToDummies(): void
    {
        $s = new Series('c', ['a', 'b', 'a']);
        $df = $s->toDummies();
        $this->assertInstanceOf(DataFrame::class, $df);
        $this->assertEquals(['c_a', 'c_b'], $df->columns);
        $this->assertEquals(3, $df->height());
    }

    public function testZipWith(): void
    {
        $s = new Series('x', [1, 2, 3, 4]);
        $mask = new Series('m', [true, false, true, false]);
        $other = new Series('o', [10, 20, 30, 40]);
        $this->assertEquals([1, 20, 3, 40], $s->zipWith($mask, $other)->toArray());
    }

    public function testExplode(): void
    {
        $s = new Series('x', [1, 2, 3]);
        $list = $s->implode();
        $this->assertEquals([1, 2, 3], $list->explode()->toArray());
    }
}
