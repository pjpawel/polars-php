#![allow(non_snake_case)]

use crate::common::any_value_to_zval;
use crate::data_frame::PhpDataFrame;
use crate::data_type::PolarsDataType;
use crate::exception::{ExtResult, PolarsException};
use ext_php_rs::flags::DataType as PhpDataType;
use ext_php_rs::prelude::*;
use ext_php_rs::types::{ZendHashTable, Zval};
use ext_php_rs::zend::ce;
use std::collections::HashMap;

use polars::prelude::{
    AnyValue, ArgAgg, ChunkCompareEq, ChunkCompareIneq, Column, DataFrame, DataType, Dimension,
    ExplodeOptions, FillNullStrategy, IDX_DTYPE, IdxCa, IdxSize, IntoLazy, IntoSeries, NamedFrom,
    PlSmallStr, QuantileMethod, ReshapeDimension, Selector, Series, SortOptions, col, lit,
};
use polars::series::IsSorted;
use polars::sql::SQLContext;
use polars_ops::chunked_array::{
    repeat_by as repeat_by_op, top_k as top_k_op, top_k_by as top_k_by_op,
};
use polars_ops::series::{
    InterpolationMethod, RoundMode, RoundSeries, ShrinkType, ToDummies, clip as clip_op,
    clip_max as clip_max_op, clip_min as clip_min_op, cut as cut_op, interpolate as interpolate_op,
    interpolate_by as interpolate_by_op, qcut as qcut_op, rle as rle_op, rle_id as rle_id_op,
};

/// Convert PHP array values to a Series
fn zval_vec_to_series(name: &str, values: Vec<Zval>) -> ExtResult<Series> {
    let first_value: &Zval = match values.first() {
        Some(value) => value,
        None => {
            let col_values: Vec<Option<String>> = vec![None; 0];
            return Ok(Series::new(name.into(), col_values));
        }
    };

    match first_value.get_type() {
        PhpDataType::Bool | PhpDataType::True | PhpDataType::False => {
            let col_values: Vec<Option<bool>> = values.iter().map(|v| v.bool()).collect();
            Ok(Series::new(name.into(), col_values))
        }
        PhpDataType::Long => {
            let col_values: Vec<Option<i64>> = values.iter().map(|v| v.long()).collect();
            Ok(Series::new(name.into(), col_values))
        }
        PhpDataType::Double => {
            let col_values: Vec<Option<f64>> = values.iter().map(|v| v.double()).collect();
            Ok(Series::new(name.into(), col_values))
        }
        PhpDataType::String => {
            let col_values: Vec<Option<String>> = values.iter().map(|v| v.string()).collect();
            Ok(Series::new(name.into(), col_values))
        }
        PhpDataType::Null => {
            let col_values: Vec<Option<String>> = vec![None; values.len()];
            Ok(Series::new(name.into(), col_values))
        }
        _ => Err(PolarsException::new(format!(
            "Unsupported type '{}' for Series",
            first_value.get_type()
        ))),
    }
}

#[php_class]
#[php(name = "Polars\\Series")]
#[php(implements(ce = ce::arrayaccess, stub = "\\ArrayAccess"))]
#[php(implements(ce = ce::countable, stub = "\\Countable"))]
#[derive(Clone)]
pub struct PhpSeries {
    pub inner: Series,
}

#[php_impl]
#[php(change_method_case = "camelCase")]
impl PhpSeries {
    // ==================== Constructor ====================

    /// Create a new Series from a PHP array
    ///
    /// # Example (PHP)
    /// ```php
    /// $s = new Series('values', [1, 2, 3, 4, 5]);
    /// $s = new Series('names', ['Alice', 'Bob', 'Charlie']);
    /// ```
    #[php(defaults(name = "".to_string()))]
    pub fn __construct(name: String, values: &ZendHashTable) -> ExtResult<Self> {
        let vals: Vec<Zval> = values.values().map(|v: &Zval| v.shallow_clone()).collect();
        let series = zval_vec_to_series(&name, vals)?;
        Ok(Self { inner: series })
    }

    // ==================== ArrayAccess Implementation ====================

    /// Check if an index exists
    #[php(name = "offsetExists")]
    pub fn offset_exists(&self, offset: &Zval) -> bool {
        if let Some(idx) = offset.long() {
            let idx = if idx < 0 {
                (self.inner.len() as i64 + idx) as usize
            } else {
                idx as usize
            };
            return idx < self.inner.len();
        }
        false
    }

    /// Get value at index
    #[php(name = "offsetGet")]
    pub fn offset_get(&self, offset: &Zval) -> ExtResult<Zval> {
        if let Some(idx) = offset.long() {
            let idx = if idx < 0 {
                (self.inner.len() as i64 + idx) as usize
            } else {
                idx as usize
            };
            if idx >= self.inner.len() {
                return Err(PolarsException::new(format!(
                    "Index {} out of bounds for Series with {} elements",
                    idx,
                    self.inner.len()
                )));
            }
            let value = self.inner.get(idx).map_err(|e| {
                PolarsException::new(format!("Failed to get value at index {}: {}", idx, e))
            })?;
            return any_value_to_zval(value);
        }
        Err(PolarsException::new(
            "Series index must be an integer".to_string(),
        ))
    }

    /// Set value at index - not supported
    /// @return void
    #[php(name = "offsetSet")]
    pub fn offset_set(&mut self, _offset: &Zval, _value: &Zval) -> ExtResult<()> {
        Err(PolarsException::new(
            "Series does not support item assignment".to_string(),
        ))
    }

    /// Unset value at index - not supported
    /// @return void
    #[php(name = "offsetUnset")]
    pub fn offset_unset(&mut self, _offset: &Zval) -> ExtResult<()> {
        Err(PolarsException::new(
            "Series does not support unsetting values".to_string(),
        ))
    }

    // ==================== Countable Implementation ====================

    /// Get the number of elements (Countable interface)
    #[php(name = "count")]
    pub fn php_count(&self) -> i64 {
        self.inner.len() as i64
    }

    // ==================== Attributes ====================

    /// Get the name of the Series
    #[php(getter)]
    pub fn get_name(&self) -> String {
        self.inner.name().to_string()
    }

    /// Get the data type of the Series
    #[php(getter)]
    pub fn get_dtype(&self) -> PolarsDataType {
        self.inner.dtype().clone().into()
    }

    /// Get the shape of the Series as [length]
    #[php(getter)]
    pub fn get_shape(&self) -> Vec<usize> {
        vec![self.inner.len()]
    }

    /// Get flags that are set on the Series
    #[php(name = "getFlags")]
    pub fn get_flags(&self) -> HashMap<String, bool> {
        let mut out = HashMap::new();
        let sorted = self.inner.is_sorted_flag();
        out.insert("SORTED_ASC".to_string(), sorted == IsSorted::Ascending);
        out.insert("SORTED_DESC".to_string(), sorted == IsSorted::Descending);

        if matches!(self.inner.dtype(), DataType::List(_)) {
            out.insert(
                "FAST_EXPLODE".to_string(),
                self.inner.get_flags().can_fast_explode_list(),
            );
        }

        out
    }

    /// Get the number of elements in the Series
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Check if Series is empty
    #[php(name = "isEmpty")]
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    // ==================== Element Access ====================

    /// Get the first n elements
    #[php(defaults(n = 10))]
    pub fn head(&self, n: i64) -> Self {
        Self {
            inner: self.inner.head(Some(n as usize)),
        }
    }

    /// Get the last n elements
    #[php(defaults(n = 10))]
    pub fn tail(&self, n: i64) -> Self {
        Self {
            inner: self.inner.tail(Some(n as usize)),
        }
    }

    /// Get a single value from the Series (must have exactly one element)
    pub fn item(&self) -> ExtResult<Zval> {
        if self.inner.len() != 1 {
            return Err(PolarsException::new(format!(
                "Series must have exactly one element to call item(). Got {} elements",
                self.inner.len()
            )));
        }
        let value = self
            .inner
            .get(0)
            .map_err(|e| PolarsException::new(format!("Failed to get value: {}", e)))?;
        any_value_to_zval(value)
    }

    /// Get the first element
    pub fn first(&self) -> ExtResult<Zval> {
        if self.inner.is_empty() {
            return Err(PolarsException::new("Series is empty".to_string()));
        }
        let value = self
            .inner
            .get(0)
            .map_err(|e| PolarsException::new(format!("Failed to get first value: {}", e)))?;
        any_value_to_zval(value)
    }

    /// Get the last element
    pub fn last(&self) -> ExtResult<Zval> {
        if self.inner.is_empty() {
            return Err(PolarsException::new("Series is empty".to_string()));
        }
        let idx = self.inner.len() - 1;
        let value = self
            .inner
            .get(idx)
            .map_err(|e| PolarsException::new(format!("Failed to get last value: {}", e)))?;
        any_value_to_zval(value)
    }

    /// Extract a slice of the Series
    pub fn slice(&self, offset: i64, length: i64) -> Self {
        Self {
            inner: self.inner.slice(offset, length as usize),
        }
    }

    // ==================== Aggregation Methods ====================

    /// Get the sum of all values
    pub fn sum(&self) -> ExtResult<Zval> {
        let result = self
            .inner
            .sum_reduce()
            .map_err(|e| PolarsException::new(format!("Cannot compute sum: {}", e)))?;
        any_value_to_zval(result.value().clone())
    }

    /// Get the mean of all values
    pub fn mean(&self) -> ExtResult<f64> {
        self.inner
            .mean()
            .ok_or_else(|| PolarsException::new("Cannot compute mean for this type".to_string()))
    }

    /// Get the median of all values
    pub fn median(&self) -> ExtResult<f64> {
        self.inner
            .median()
            .ok_or_else(|| PolarsException::new("Cannot compute median for this type".to_string()))
    }

    /// Get the minimum value
    pub fn min(&self) -> ExtResult<Zval> {
        let result = self
            .inner
            .min_reduce()
            .map_err(|e| PolarsException::new(format!("Cannot compute min: {}", e)))?;
        any_value_to_zval(result.value().clone())
    }

    /// Get the maximum value
    pub fn max(&self) -> ExtResult<Zval> {
        let result = self
            .inner
            .max_reduce()
            .map_err(|e| PolarsException::new(format!("Cannot compute max: {}", e)))?;
        any_value_to_zval(result.value().clone())
    }

    /// Get the standard deviation
    #[php(defaults(ddof = 1))]
    pub fn std(&self, ddof: u8) -> ExtResult<f64> {
        self.inner
            .std(ddof)
            .ok_or_else(|| PolarsException::new("Cannot compute std for this type".to_string()))
    }

    /// Get the variance
    #[php(name = "variance", defaults(ddof = 1))]
    pub fn variance(&self, ddof: u8) -> ExtResult<f64> {
        self.inner.var(ddof).ok_or_else(|| {
            PolarsException::new("Cannot compute variance for this type".to_string())
        })
    }

    /// Get the product of all values
    pub fn product(&self) -> ExtResult<Zval> {
        let result = self
            .inner
            .product()
            .map_err(|e| PolarsException::new(format!("Cannot compute product: {}", e)))?;
        any_value_to_zval(result.value().clone())
    }

    /// Count non-null values
    #[php(name = "countNonNull")]
    pub fn count_non_null(&self) -> usize {
        self.inner.len() - self.inner.null_count()
    }

    /// Count null values
    #[php(name = "nullCount")]
    pub fn null_count(&self) -> usize {
        self.inner.null_count()
    }

    /// Count unique values
    #[php(name = "nUnique")]
    pub fn n_unique(&self) -> ExtResult<usize> {
        self.inner
            .n_unique()
            .map_err(|e| PolarsException::new(format!("Cannot count unique values: {}", e)))
    }

    /// Get the index of the maximum value
    #[php(name = "argMax")]
    pub fn arg_max(&self) -> ExtResult<Zval> {
        let mut zval = Zval::new();
        if let Some(idx) = self.inner.arg_max() {
            zval.set_long(idx as i64);
        }
        Ok(zval)
    }

    /// Get the index of the minimum value
    #[php(name = "argMin")]
    pub fn arg_min(&self) -> ExtResult<Zval> {
        let mut zval = Zval::new();
        if let Some(idx) = self.inner.arg_min() {
            zval.set_long(idx as i64);
        }
        Ok(zval)
    }

    /// Aggregate all values into a single list
    pub fn implode(&self) -> ExtResult<Self> {
        let result = self
            .inner
            .implode()
            .map_err(|e| PolarsException::new(format!("Cannot implode: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    /// Get the mode (most common value(s))
    pub fn mode(&self) -> ExtResult<Self> {
        let series = polars_ops::chunked_array::mode::mode(&self.inner, true)
            .map_err(|e| PolarsException::new(format!("Cannot compute mode: {}", e)))?;
        Ok(Self { inner: series })
    }

    /// Get the quantile value
    /// @param string $method One of: nearest, lower, higher, midpoint, linear, equiprobable
    #[php(defaults(method = "linear".to_string()))]
    pub fn quantile(&self, quantile: f64, method: String) -> ExtResult<Zval> {
        let qm = match method.as_str() {
            "nearest" => QuantileMethod::Nearest,
            "lower" => QuantileMethod::Lower,
            "higher" => QuantileMethod::Higher,
            "midpoint" => QuantileMethod::Midpoint,
            "linear" => QuantileMethod::Linear,
            "equiprobable" => QuantileMethod::Equiprobable,
            _ => {
                return Err(PolarsException::new(format!(
                    "Unknown quantile method: '{}'. Use: nearest, lower, higher, midpoint, linear, equiprobable",
                    method
                )));
            }
        };
        let result = self
            .inner
            .quantile_reduce(quantile, qm)
            .map_err(|e| PolarsException::new(format!("Cannot compute quantile: {}", e)))?;
        any_value_to_zval(result.value().clone())
    }

    /// Get the maximum value, propagating NaN
    #[php(name = "nanMax")]
    pub fn nan_max(&self) -> ExtResult<Zval> {
        if !matches!(self.inner.dtype(), DataType::Float32 | DataType::Float64) {
            return Err(PolarsException::new(
                "nanMax only works on float types".to_string(),
            ));
        }
        let has_nan = self
            .inner
            .is_nan()
            .map_err(|e| PolarsException::new(format!("Cannot check NaN: {}", e)))?;
        if has_nan.any() {
            let mut zval = Zval::new();
            zval.set_double(f64::NAN);
            return Ok(zval);
        }
        let result = self
            .inner
            .max_reduce()
            .map_err(|e| PolarsException::new(format!("Cannot compute nanMax: {}", e)))?;
        any_value_to_zval(result.value().clone())
    }

    /// Get the minimum value, propagating NaN
    #[php(name = "nanMin")]
    pub fn nan_min(&self) -> ExtResult<Zval> {
        if !matches!(self.inner.dtype(), DataType::Float32 | DataType::Float64) {
            return Err(PolarsException::new(
                "nanMin only works on float types".to_string(),
            ));
        }
        let has_nan = self
            .inner
            .is_nan()
            .map_err(|e| PolarsException::new(format!("Cannot check NaN: {}", e)))?;
        if has_nan.any() {
            let mut zval = Zval::new();
            zval.set_double(f64::NAN);
            return Ok(zval);
        }
        let result = self
            .inner
            .min_reduce()
            .map_err(|e| PolarsException::new(format!("Cannot compute nanMin: {}", e)))?;
        any_value_to_zval(result.value().clone())
    }

    /// Get value from this Series at the index of the maximum of another Series
    #[php(name = "maxBy")]
    pub fn max_by(&self, other: &PhpSeries) -> ExtResult<Zval> {
        let idx = other.inner.arg_max().ok_or_else(|| {
            PolarsException::new(
                "Cannot find argMax of other Series (empty or all null)".to_string(),
            )
        })?;
        if idx >= self.inner.len() {
            return Err(PolarsException::new(format!(
                "Index {} from other Series out of bounds for Series with {} elements",
                idx,
                self.inner.len()
            )));
        }
        let value = self.inner.get(idx).map_err(|e| {
            PolarsException::new(format!("Failed to get value at index {}: {}", idx, e))
        })?;
        any_value_to_zval(value)
    }

    /// Get value from this Series at the index of the minimum of another Series
    #[php(name = "minBy")]
    pub fn min_by(&self, other: &PhpSeries) -> ExtResult<Zval> {
        let idx = other.inner.arg_min().ok_or_else(|| {
            PolarsException::new(
                "Cannot find argMin of other Series (empty or all null)".to_string(),
            )
        })?;
        if idx >= self.inner.len() {
            return Err(PolarsException::new(format!(
                "Index {} from other Series out of bounds for Series with {} elements",
                idx,
                self.inner.len()
            )));
        }
        let value = self.inner.get(idx).map_err(|e| {
            PolarsException::new(format!("Failed to get value at index {}: {}", idx, e))
        })?;
        any_value_to_zval(value)
    }

    // ==================== Descriptive Methods ====================

    /// Get the length of each chunk
    #[php(name = "chunkLengths")]
    pub fn chunk_lengths(&self) -> Vec<usize> {
        self.inner.chunk_lengths().collect()
    }

    /// Get the number of chunks
    #[php(name = "nChunks")]
    pub fn n_chunks(&self) -> usize {
        self.inner.n_chunks()
    }

    /// Get the estimated memory size of the Series in bytes
    #[php(name = "estimatedSize")]
    pub fn estimated_size(&self) -> usize {
        self.inner.estimated_size()
    }

    /// Check if the Series contains any null values
    #[php(name = "hasNulls")]
    pub fn has_nulls(&self) -> bool {
        self.inner.has_nulls()
    }

    /// Check if the Series has a validity bitmap
    #[php(name = "hasValidity")]
    pub fn has_validity(&self) -> bool {
        self.inner.chunks().iter().any(|chunk| chunk.validity().is_some())
    }

    /// Check which values are duplicated
    #[php(name = "isDuplicated")]
    pub fn is_duplicated(&self) -> ExtResult<Self> {
        let result = polars_ops::series::is_duplicated(&self.inner)
            .map_err(|e| PolarsException::new(format!("Cannot compute isDuplicated: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    /// Check which values are unique (not duplicated)
    #[php(name = "isUnique")]
    pub fn is_unique(&self) -> ExtResult<Self> {
        let result = polars_ops::series::is_unique(&self.inner)
            .map_err(|e| PolarsException::new(format!("Cannot compute isUnique: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    /// Check which values are the first occurrence of a distinct value
    #[php(name = "isFirstDistinct")]
    pub fn is_first_distinct(&self) -> ExtResult<Self> {
        let result = polars_ops::series::is_first_distinct(&self.inner)
            .map_err(|e| PolarsException::new(format!("Cannot compute isFirstDistinct: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    /// Check which values are the last occurrence of a distinct value
    #[php(name = "isLastDistinct")]
    pub fn is_last_distinct(&self) -> ExtResult<Self> {
        let result = polars_ops::series::is_last_distinct(&self.inner)
            .map_err(|e| PolarsException::new(format!("Cannot compute isLastDistinct: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    /// Check which numeric values are finite
    #[php(name = "isFinite")]
    pub fn is_finite(&self) -> ExtResult<Self> {
        let result = self
            .inner
            .is_finite()
            .map_err(|e| PolarsException::new(format!("Cannot check isFinite: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    /// Check which numeric values are infinite
    #[php(name = "isInfinite")]
    pub fn is_infinite(&self) -> ExtResult<Self> {
        let result = self
            .inner
            .is_infinite()
            .map_err(|e| PolarsException::new(format!("Cannot check isInfinite: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    /// Check if the Series is sorted
    #[php(name = "isSorted", defaults(descending = false))]
    pub fn is_sorted(&self, descending: bool) -> ExtResult<bool> {
        let name = self.inner.name().clone();
        let df = DataFrame::new_infer_height(vec![Column::from(self.inner.clone())])
            .map_err(|e| PolarsException::new(format!("isSorted failed: {}", e)))?;
        let out = df
            .lazy()
            .select([col(name.as_str()).is_sorted(Some(descending), None)])
            .collect()
            .map_err(|e| PolarsException::new(format!("isSorted failed: {}", e)))?;
        let s = out
            .column(name.as_str())
            .map_err(|e| PolarsException::new(format!("isSorted failed: {}", e)))?
            .as_materialized_series_maintain_scalar();
        match s.get(0) {
            Ok(AnyValue::Boolean(b)) => Ok(b),
            _ => Ok(false),
        }
    }

    /// Check which values are present in another Series or array
    /// @param \Polars\Series|array $other
    #[php(name = "isIn", defaults(nullsEqual = false))]
    pub fn is_in(&self, other: &Zval, nullsEqual: bool) -> ExtResult<Self> {
        let other_series = zval_to_series_arg(other)?
            .cast(self.inner.dtype())
            .map_err(|e| PolarsException::new(format!("isIn failed to cast values: {}", e)))?;
        let other_list = other_series
            .implode()
            .map_err(|e| PolarsException::new(format!("isIn failed: {}", e)))?
            .into_series();
        let name = self.inner.name().clone();
        let df = DataFrame::new_infer_height(vec![Column::from(self.inner.clone())])
            .map_err(|e| PolarsException::new(format!("isIn failed: {}", e)))?;
        let out = df
            .lazy()
            .select([col(name.as_str()).is_in(lit(other_list), nullsEqual)])
            .collect()
            .map_err(|e| PolarsException::new(format!("isIn failed: {}", e)))?;
        let result = out
            .column(name.as_str())
            .map_err(|e| PolarsException::new(format!("isIn failed: {}", e)))?
            .as_materialized_series_maintain_scalar();
        Ok(Self { inner: result })
    }

    /// Get the lower bound of the values that the dtype can hold
    #[php(name = "lowerBound")]
    pub fn lower_bound(&self) -> ExtResult<Zval> {
        let name = self.inner.name().clone();
        let df = DataFrame::new_infer_height(vec![Column::from(self.inner.clone())])
            .map_err(|e| PolarsException::new(format!("lowerBound failed: {}", e)))?;
        let out = df
            .lazy()
            .select([col(name.as_str()).lower_bound()])
            .collect()
            .map_err(|e| PolarsException::new(format!("lowerBound failed: {}", e)))?;
        let s = out
            .column(name.as_str())
            .map_err(|e| PolarsException::new(format!("lowerBound failed: {}", e)))?
            .as_materialized_series_maintain_scalar();
        let value = s
            .get(0)
            .map_err(|e| PolarsException::new(format!("lowerBound failed: {}", e)))?
            .into_static();
        any_value_to_zval(value)
    }

    /// Get the upper bound of the values that the dtype can hold
    #[php(name = "upperBound")]
    pub fn upper_bound(&self) -> ExtResult<Zval> {
        let name = self.inner.name().clone();
        let df = DataFrame::new_infer_height(vec![Column::from(self.inner.clone())])
            .map_err(|e| PolarsException::new(format!("upperBound failed: {}", e)))?;
        let out = df
            .lazy()
            .select([col(name.as_str()).upper_bound()])
            .collect()
            .map_err(|e| PolarsException::new(format!("upperBound failed: {}", e)))?;
        let s = out
            .column(name.as_str())
            .map_err(|e| PolarsException::new(format!("upperBound failed: {}", e)))?
            .as_materialized_series_maintain_scalar();
        let value = s
            .get(0)
            .map_err(|e| PolarsException::new(format!("upperBound failed: {}", e)))?
            .into_static();
        any_value_to_zval(value)
    }

    /// Get the count of each unique value (in order of appearance)
    #[php(name = "uniqueCounts")]
    pub fn unique_counts(&self) -> ExtResult<Self> {
        let result = polars_ops::series::unique_counts(&self.inner)
            .map_err(|e| PolarsException::new(format!("Cannot compute uniqueCounts: {}", e)))?;
        Ok(Self { inner: result })
    }

    /// Get a DataFrame with the unique values and their counts
    #[php(name = "valueCounts", defaults(sort = false, parallel = false, countName = "count".to_string(), normalize = false))]
    pub fn value_counts(
        &self,
        sort: bool,
        parallel: bool,
        countName: String,
        normalize: bool,
    ) -> ExtResult<PhpDataFrame> {
        let name = self.inner.name().clone();
        if name.as_str() == countName {
            return Err(PolarsException::new(format!(
                "valueCounts count column name '{}' duplicates the Series name",
                countName
            )));
        }
        let df = DataFrame::new_infer_height(vec![Column::from(self.inner.clone())])
            .map_err(|e| PolarsException::new(format!("valueCounts failed: {}", e)))?;
        let out = df
            .lazy()
            .select([col(name.as_str()).value_counts(sort, parallel, &countName, normalize)])
            .unnest(
                Selector::ByName {
                    names: vec![name.clone()].into(),
                    strict: true,
                },
                None,
            )
            .collect()
            .map_err(|e| PolarsException::new(format!("valueCounts failed: {}", e)))?;
        Ok(PhpDataFrame::from(out))
    }

    /// Get a DataFrame with descriptive statistics of the Series
    pub fn describe(&self) -> ExtResult<PhpDataFrame> {
        let name = self.inner.name().clone();
        if self.inner.dtype().is_numeric() {
            let s = self
                .inner
                .cast(&DataType::Float64)
                .map_err(|e| PolarsException::new(format!("describe failed: {}", e)))?;
            let min = s
                .min_reduce()
                .ok()
                .and_then(|sc| any_value_to_f64(sc.value()));
            let max = s
                .max_reduce()
                .ok()
                .and_then(|sc| any_value_to_f64(sc.value()));
            let q25 = s
                .quantile_reduce(0.25, QuantileMethod::Linear)
                .ok()
                .and_then(|sc| any_value_to_f64(sc.value()));
            let q50 = s
                .quantile_reduce(0.5, QuantileMethod::Linear)
                .ok()
                .and_then(|sc| any_value_to_f64(sc.value()));
            let q75 = s
                .quantile_reduce(0.75, QuantileMethod::Linear)
                .ok()
                .and_then(|sc| any_value_to_f64(sc.value()));
            let stats: Vec<&str> = vec![
                "count", "null_count", "mean", "std", "min", "25%", "50%", "75%", "max",
            ];
            let values: Vec<Option<f64>> = vec![
                Some(self.inner.len() as f64),
                Some(self.inner.null_count() as f64),
                s.mean(),
                s.std(1),
                min,
                q25,
                q50,
                q75,
                max,
            ];
            let stat_col = Column::new(PlSmallStr::from("statistic"), stats);
            let val_col = Column::new(name, values);
            let df = DataFrame::new_infer_height(vec![stat_col, val_col])
                .map_err(|e| PolarsException::new(format!("describe failed: {}", e)))?;
            Ok(PhpDataFrame::from(df))
        } else {
            let min = self
                .inner
                .min_reduce()
                .ok()
                .map(|sc| any_value_to_display(sc.value()));
            let max = self
                .inner
                .max_reduce()
                .ok()
                .map(|sc| any_value_to_display(sc.value()));
            let stats: Vec<&str> = vec!["count", "null_count", "min", "max"];
            let values: Vec<String> = vec![
                self.inner.len().to_string(),
                self.inner.null_count().to_string(),
                min.unwrap_or_else(|| "null".to_string()),
                max.unwrap_or_else(|| "null".to_string()),
            ];
            let stat_col = Column::new(PlSmallStr::from("statistic"), stats);
            let val_col = Column::new(name, values);
            let df = DataFrame::new_infer_height(vec![stat_col, val_col])
                .map_err(|e| PolarsException::new(format!("describe failed: {}", e)))?;
            Ok(PhpDataFrame::from(df))
        }
    }

    // ==================== Boolean Operations ====================

    /// Check which values are null
    #[php(name = "isNull")]
    pub fn is_null(&self) -> Self {
        Self {
            inner: self.inner.is_null().into_series(),
        }
    }

    /// Check which values are not null
    #[php(name = "isNotNull")]
    pub fn is_not_null(&self) -> Self {
        Self {
            inner: self.inner.is_not_null().into_series(),
        }
    }

    /// Check which values are NaN
    #[php(name = "isNan")]
    pub fn is_nan(&self) -> ExtResult<Self> {
        let result = self
            .inner
            .is_nan()
            .map_err(|e| PolarsException::new(format!("Cannot check NaN: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    /// Check which values are not NaN
    #[php(name = "isNotNan")]
    pub fn is_not_nan(&self) -> ExtResult<Self> {
        let result = self
            .inner
            .is_not_nan()
            .map_err(|e| PolarsException::new(format!("Cannot check not NaN: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    /// Check if any value is true (for boolean Series)
    pub fn any(&self) -> ExtResult<bool> {
        let ca = self.inner.bool().map_err(|e| {
            PolarsException::new(format!("Series must be boolean type for any(): {}", e))
        })?;
        Ok(ca.any())
    }

    /// Check if all values are true (for boolean Series)
    pub fn all(&self) -> ExtResult<bool> {
        let ca = self.inner.bool().map_err(|e| {
            PolarsException::new(format!("Series must be boolean type for all(): {}", e))
        })?;
        Ok(ca.all())
    }

    // ==================== Comparison Operations ====================

    /// Element-wise equality comparison
    /// @param int|float|string|bool|null $other
    pub fn eq(&self, other: &Zval) -> ExtResult<Self> {
        let other_series = zval_to_scalar_series(&self.inner, other)?;
        let result = self
            .inner
            .equal(&other_series)
            .map_err(|e| PolarsException::new(format!("Comparison failed: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    /// Element-wise inequality comparison
    /// @param int|float|string|bool|null $other
    pub fn ne(&self, other: &Zval) -> ExtResult<Self> {
        let other_series = zval_to_scalar_series(&self.inner, other)?;
        let result = self
            .inner
            .not_equal(&other_series)
            .map_err(|e| PolarsException::new(format!("Comparison failed: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    /// Element-wise less than comparison
    /// @param int|float|string|bool|null $other
    pub fn lt(&self, other: &Zval) -> ExtResult<Self> {
        let other_series = zval_to_scalar_series(&self.inner, other)?;
        let result = self
            .inner
            .lt(&other_series)
            .map_err(|e| PolarsException::new(format!("Comparison failed: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    /// Element-wise less than or equal comparison
    /// @param int|float|string|bool|null $other
    pub fn le(&self, other: &Zval) -> ExtResult<Self> {
        let other_series = zval_to_scalar_series(&self.inner, other)?;
        let result = self
            .inner
            .lt_eq(&other_series)
            .map_err(|e| PolarsException::new(format!("Comparison failed: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    /// Element-wise greater than comparison
    /// @param int|float|string|bool|null $other
    pub fn gt(&self, other: &Zval) -> ExtResult<Self> {
        let other_series = zval_to_scalar_series(&self.inner, other)?;
        let result = self
            .inner
            .gt(&other_series)
            .map_err(|e| PolarsException::new(format!("Comparison failed: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    /// Element-wise greater than or equal comparison
    /// @param int|float|string|bool|null $other
    pub fn ge(&self, other: &Zval) -> ExtResult<Self> {
        let other_series = zval_to_scalar_series(&self.inner, other)?;
        let result = self
            .inner
            .gt_eq(&other_series)
            .map_err(|e| PolarsException::new(format!("Comparison failed: {}", e)))?;
        Ok(Self {
            inner: result.into_series(),
        })
    }

    // ==================== Data Manipulation ====================

    /// Sort the Series
    #[php(defaults(descending = false, nullsLast = true))]
    pub fn sort(&self, descending: bool, nullsLast: bool) -> ExtResult<Self> {
        let options = SortOptions::default()
            .with_order_descending(descending)
            .with_nulls_last(nullsLast);
        let sorted = self
            .inner
            .sort(options)
            .map_err(|e| PolarsException::new(format!("Sort failed: {}", e)))?;
        Ok(Self { inner: sorted })
    }

    /// Reverse the Series
    pub fn reverse(&self) -> Self {
        Self {
            inner: self.inner.reverse(),
        }
    }

    /// Get unique values
    pub fn unique(&self) -> ExtResult<Self> {
        let unique = self
            .inner
            .unique()
            .map_err(|e| PolarsException::new(format!("Failed to get unique values: {}", e)))?;
        Ok(Self { inner: unique })
    }

    /// Remove null values
    #[php(name = "dropNulls")]
    pub fn drop_nulls(&self) -> Self {
        Self {
            inner: self.inner.drop_nulls(),
        }
    }

    /// Fill null values using forward strategy
    #[php(name = "fillNullForward")]
    pub fn fill_null_forward(&self) -> ExtResult<Self> {
        let filled = self
            .inner
            .fill_null(FillNullStrategy::Forward(None))
            .map_err(|e| PolarsException::new(format!("Failed to fill null values: {}", e)))?;
        Ok(Self { inner: filled })
    }

    /// Fill null values using backward strategy
    #[php(name = "fillNullBackward")]
    pub fn fill_null_backward(&self) -> ExtResult<Self> {
        let filled = self
            .inner
            .fill_null(FillNullStrategy::Backward(None))
            .map_err(|e| PolarsException::new(format!("Failed to fill null values: {}", e)))?;
        Ok(Self { inner: filled })
    }

    /// Fill null values with the mean
    #[php(name = "fillNullMean")]
    pub fn fill_null_mean(&self) -> ExtResult<Self> {
        let filled = self
            .inner
            .fill_null(FillNullStrategy::Mean)
            .map_err(|e| PolarsException::new(format!("Failed to fill null values: {}", e)))?;
        Ok(Self { inner: filled })
    }

    /// Fill null values with zero
    #[php(name = "fillNullZero")]
    pub fn fill_null_zero(&self) -> ExtResult<Self> {
        let filled = self
            .inner
            .fill_null(FillNullStrategy::Zero)
            .map_err(|e| PolarsException::new(format!("Failed to fill null values: {}", e)))?;
        Ok(Self { inner: filled })
    }

    // ==================== Utility Methods ====================

    /// Convert Series to PHP array
    #[php(name = "toArray")]
    pub fn to_array(&self) -> ExtResult<Vec<Zval>> {
        let mut result = Vec::with_capacity(self.inner.len());
        for idx in 0..self.inner.len() {
            let value = self.inner.get(idx).map_err(|e| {
                PolarsException::new(format!("Failed to get value at index {}: {}", idx, e))
            })?;
            result.push(any_value_to_zval(value)?);
        }
        Ok(result)
    }

    /// Rename the Series
    pub fn rename(&self, name: String) -> Self {
        let mut s = self.inner.clone();
        s.rename(name.into());
        Self { inner: s }
    }

    /// Create an alias for the Series (same as rename)
    pub fn alias(&self, name: String) -> Self {
        self.rename(name)
    }

    /// Create a copy of the Series
    pub fn copy(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }

    /// Cast Series to a different data type
    /// @param string $dtype One of: 'int8', 'int16', 'int32', 'int64', 'uint8', 'uint16', 'uint32', 'uint64', 'float32', 'float64', 'bool', 'string'
    pub fn cast(&self, dtype: String) -> ExtResult<Self> {
        let target_type = crate::common::parse_dtype(&dtype)?;
        let casted = self
            .inner
            .cast(&target_type)
            .map_err(|e| PolarsException::new(format!("Cast to {} failed: {}", dtype, e)))?;
        Ok(Self { inner: casted })
    }

    // ==================== Modify/Select (in-place) ====================

    /// Append another Series to this one (in place)
    pub fn append(&mut self, other: &PhpSeries) -> ExtResult<()> {
        self.inner
            .append(&other.inner)
            .map(|_| ())
            .map_err(|e| PolarsException::new(format!("append failed: {}", e)))
    }

    /// Extend this Series with the values of another Series (in place)
    pub fn extend(&mut self, other: &PhpSeries) -> ExtResult<()> {
        self.inner
            .extend(&other.inner)
            .map(|_| ())
            .map_err(|e| PolarsException::new(format!("extend failed: {}", e)))
    }

    /// Clear the Series in place, keeping at most the first n elements (retains the dtype)
    #[php(defaults(n = 0))]
    pub fn clear(&mut self, n: i64) -> ExtResult<()> {
        self.inner = if n <= 0 {
            self.inner.clear()
        } else {
            self.inner.head(Some(n as usize))
        };
        Ok(())
    }

    /// Extend the Series in place with n copies of a constant value
    pub fn extend_constant(&mut self, value: &Zval, n: i64) -> ExtResult<()> {
        let av = zval_to_any_value(value)?;
        let extended = self
            .inner
            .extend_constant(av, n.max(0) as usize)
            .map_err(|e| PolarsException::new(format!("extendConstant failed: {}", e)))?;
        self.inner = extended;
        Ok(())
    }

    /// Set values where the boolean mask is true (in place)
    pub fn set(&mut self, mask: &PhpSeries, value: &Zval) -> ExtResult<()> {
        let mask_ca = mask.inner.bool().map_err(|e| {
            PolarsException::new(format!("set() mask must be a boolean Series: {}", e))
        })?;
        let value_series = zval_to_typed_scalar_series(&self.inner, value)?;
        self.inner = value_series
            .zip_with(mask_ca, &self.inner)
            .map_err(|e| PolarsException::new(format!("set failed: {}", e)))?;
        Ok(())
    }

    /// Set values at the given index locations (in place)
    pub fn scatter(&mut self, indices: &ZendHashTable, values: &PhpSeries) -> ExtResult<()> {
        let idx = zval_array_to_vec_i64(indices)?;
        let n = self.inner.len();
        let values = values
            .inner
            .cast(self.inner.dtype())
            .map_err(|e| PolarsException::new(format!("scatter values cast failed: {}", e)))?;
        if values.len() != idx.len() {
            return Err(PolarsException::new(format!(
                "scatter requires indices and values of equal length, got {} and {}",
                idx.len(),
                values.len()
            )));
        }
        let mut out: Vec<AnyValue<'static>> = Vec::with_capacity(n);
        for i in 0..n {
            out.push(
                self.inner
                    .get(i)
                    .map(|av| av.into_static())
                    .unwrap_or(AnyValue::Null),
            );
        }
        for (k, pos) in idx.iter().enumerate() {
            if *pos < 0 || *pos as usize >= n {
                return Err(PolarsException::new(format!(
                    "scatter index {} out of bounds for Series with {} elements",
                    pos, n
                )));
            }
            out[*pos as usize] = values
                .get(k)
                .map(|av| av.into_static())
                .unwrap_or(AnyValue::Null);
        }
        self.inner = Series::from_any_values_and_dtype(
            self.inner.name().clone(),
            &out,
            self.inner.dtype(),
            true,
        )
        .map_err(|e| PolarsException::new(format!("scatter failed: {}", e)))?;
        Ok(())
    }

    // ==================== Modify/Select (new Series) ====================

    /// Get the index values that would sort this Series
    #[php(name = "argSort", defaults(descending = false, nullsLast = false))]
    pub fn arg_sort(&self, descending: bool, nullsLast: bool) -> ExtResult<Self> {
        let options = SortOptions::default()
            .with_order_descending(descending)
            .with_nulls_last(nullsLast);
        let idx = self.inner.arg_sort(options);
        Ok(Self {
            inner: idx.into_series(),
        })
    }

    /// Return the k largest elements
    #[php(defaults(k = 5))]
    pub fn top_k(&self, k: i64) -> ExtResult<Self> {
        if k < 0 {
            return Err(PolarsException::new("topK k must be >= 0".to_string()));
        }
        let k_col = Column::from(Series::new(
            PlSmallStr::from_static("k"),
            vec![k as IdxSize],
        ));
        let cols = [Column::from(self.inner.clone()), k_col];
        let out = top_k_op(&cols, false)
            .map_err(|e| PolarsException::new(format!("topK failed: {}", e)))?;
        Ok(Self {
            inner: out.as_materialized_series_maintain_scalar(),
        })
    }

    /// Return the k smallest elements
    #[php(defaults(k = 5))]
    pub fn bottom_k(&self, k: i64) -> ExtResult<Self> {
        if k < 0 {
            return Err(PolarsException::new("bottomK k must be >= 0".to_string()));
        }
        let k_col = Column::from(Series::new(
            PlSmallStr::from_static("k"),
            vec![k as IdxSize],
        ));
        let cols = [Column::from(self.inner.clone()), k_col];
        let out = top_k_op(&cols, true)
            .map_err(|e| PolarsException::new(format!("bottomK failed: {}", e)))?;
        Ok(Self {
            inner: out.as_materialized_series_maintain_scalar(),
        })
    }

    /// Return the k largest elements of this Series, ordered by the given Series
    #[php(name = "topKBy", defaults(k = 5, reverse = false))]
    pub fn top_k_by(&self, by: &ZendHashTable, k: i64, reverse: bool) -> ExtResult<Self> {
        if k < 0 {
            return Err(PolarsException::new("topKBy k must be >= 0".to_string()));
        }
        let by_series = zval_array_to_series_list(by)?;
        let k_col = Column::from(Series::new(
            PlSmallStr::from_static("k"),
            vec![k as IdxSize],
        ));
        let mut cols = vec![Column::from(self.inner.clone()), k_col];
        cols.extend(by_series.iter().cloned().map(Column::from));
        let descending = vec![reverse; by_series.len()];
        let out = top_k_by_op(&cols, descending)
            .map_err(|e| PolarsException::new(format!("topKBy failed: {}", e)))?;
        Ok(Self {
            inner: out.as_materialized_series_maintain_scalar(),
        })
    }

    /// Return the k smallest elements of this Series, ordered by the given Series
    #[php(name = "bottomKBy", defaults(k = 5, reverse = false))]
    pub fn bottom_k_by(&self, by: &ZendHashTable, k: i64, reverse: bool) -> ExtResult<Self> {
        if k < 0 {
            return Err(PolarsException::new("bottomKBy k must be >= 0".to_string()));
        }
        let by_series = zval_array_to_series_list(by)?;
        let k_col = Column::from(Series::new(
            PlSmallStr::from_static("k"),
            vec![k as IdxSize],
        ));
        let mut cols = vec![Column::from(self.inner.clone()), k_col];
        cols.extend(by_series.iter().cloned().map(Column::from));
        let descending = vec![!reverse; by_series.len()];
        let out = top_k_by_op(&cols, descending)
            .map_err(|e| PolarsException::new(format!("bottomKBy failed: {}", e)))?;
        Ok(Self {
            inner: out.as_materialized_series_maintain_scalar(),
        })
    }

    /// Round up to the nearest integer value
    pub fn ceil(&self) -> ExtResult<Self> {
        let s = self
            .inner
            .ceil()
            .map_err(|e| PolarsException::new(format!("ceil failed: {}", e)))?;
        Ok(Self { inner: s })
    }

    /// Round down to the nearest integer value
    pub fn floor(&self) -> ExtResult<Self> {
        let s = self
            .inner
            .floor()
            .map_err(|e| PolarsException::new(format!("floor failed: {}", e)))?;
        Ok(Self { inner: s })
    }

    /// Round floating point data by the given number of decimals
    #[php(defaults(decimals = 0, mode = "halfToEven".to_string()))]
    pub fn round(&self, decimals: i64, mode: String) -> ExtResult<Self> {
        let round_mode = match mode.as_str() {
            "halfToEven" | "half_to_even" => RoundMode::HalfToEven,
            "halfAwayFromZero" | "half_away_from_zero" => RoundMode::HalfAwayFromZero,
            "toZero" | "to_zero" => RoundMode::ToZero,
            _ => {
                return Err(PolarsException::new(format!(
                    "Unknown round mode: '{}'. Use: halfToEven, halfAwayFromZero, toZero",
                    mode
                )));
            }
        };
        let s = self
            .inner
            .round(decimals.max(0) as u32, round_mode)
            .map_err(|e| PolarsException::new(format!("round failed: {}", e)))?;
        Ok(Self { inner: s })
    }

    /// Round to the given number of significant figures
    #[php(name = "roundSigFigs")]
    pub fn round_sig_figs(&self, digits: i64) -> ExtResult<Self> {
        let s = self
            .inner
            .round_sig_figs(digits as i32)
            .map_err(|e| PolarsException::new(format!("roundSigFigs failed: {}", e)))?;
        Ok(Self { inner: s })
    }

    /// Truncate numeric data toward zero to the given number of decimal places
    #[php(defaults(decimals = 0))]
    pub fn truncate(&self, decimals: i64) -> ExtResult<Self> {
        let s = self
            .inner
            .truncate(decimals.max(0) as u32)
            .map_err(|e| PolarsException::new(format!("truncate failed: {}", e)))?;
        Ok(Self { inner: s })
    }

    /// Set values outside the given boundaries to the boundary value
    pub fn clip(&self, lowerBound: Option<&Zval>, upperBound: Option<&Zval>) -> ExtResult<Self> {
        let min_s = match lowerBound {
            Some(v) if v.get_type() != PhpDataType::Null => {
                Some(zval_to_typed_scalar_series(&self.inner, v)?)
            }
            _ => None,
        };
        let max_s = match upperBound {
            Some(v) if v.get_type() != PhpDataType::Null => {
                Some(zval_to_typed_scalar_series(&self.inner, v)?)
            }
            _ => None,
        };
        let result = match (&min_s, &max_s) {
            (Some(min), Some(max)) => clip_op(&self.inner, min, max),
            (Some(min), None) => clip_min_op(&self.inner, min),
            (None, Some(max)) => clip_max_op(&self.inner, max),
            (None, None) => {
                return Ok(Self {
                    inner: self.inner.clone(),
                });
            }
        };
        result
            .map(|s| Self { inner: s })
            .map_err(|e| PolarsException::new(format!("clip failed: {}", e)))
    }

    /// Bin continuous values into discrete categories delimited by breakpoints
    #[php(defaults(leftClosed = true, includeBreaks = false))]
    pub fn cut(
        &self,
        breaks: &ZendHashTable,
        labels: Option<Vec<String>>,
        leftClosed: bool,
        includeBreaks: bool,
    ) -> ExtResult<Self> {
        let breaks = zval_array_to_vec_f64(breaks)?;
        let labels = labels.map(|l| l.into_iter().map(PlSmallStr::from).collect::<Vec<_>>());
        let s = cut_op(&self.inner, breaks, labels, leftClosed, includeBreaks)
            .map_err(|e| PolarsException::new(format!("cut failed: {}", e)))?;
        Ok(Self { inner: s })
    }

    /// Bin continuous values into discrete categories based on their quantiles
    #[php(defaults(leftClosed = true, allowDuplicates = false, includeBreaks = false))]
    pub fn qcut(
        &self,
        quantiles: &ZendHashTable,
        labels: Option<Vec<String>>,
        leftClosed: bool,
        allowDuplicates: bool,
        includeBreaks: bool,
    ) -> ExtResult<Self> {
        let probs = zval_array_to_vec_f64(quantiles)?;
        let labels = labels.map(|l| l.into_iter().map(PlSmallStr::from).collect::<Vec<_>>());
        let s = qcut_op(
            &self.inner,
            probs,
            labels,
            leftClosed,
            allowDuplicates,
            includeBreaks,
        )
        .map_err(|e| PolarsException::new(format!("qcut failed: {}", e)))?;
        Ok(Self { inner: s })
    }

    /// Drop all floating point NaN values
    #[php(name = "dropNans")]
    pub fn drop_nans(&self) -> ExtResult<Self> {
        let mask = self
            .inner
            .is_not_nan()
            .map_err(|e| PolarsException::new(format!("dropNans failed: {}", e)))?;
        let s = self
            .inner
            .filter(&mask)
            .map_err(|e| PolarsException::new(format!("dropNans failed: {}", e)))?;
        Ok(Self { inner: s })
    }

    /// Explode a list Series into a flat Series
    #[php(defaults(emptyAsNull = false, keepNulls = true))]
    pub fn explode(&self, emptyAsNull: bool, keepNulls: bool) -> ExtResult<Self> {
        let options = ExplodeOptions {
            empty_as_null: emptyAsNull,
            keep_nulls: keepNulls,
        };
        let s = self
            .inner
            .explode(options)
            .map_err(|e| PolarsException::new(format!("explode failed: {}", e)))?;
        Ok(Self { inner: s })
    }

    /// Fill floating point NaN values with a fill value
    #[php(name = "fillNan")]
    pub fn fill_nan(&self, value: &Zval) -> ExtResult<Self> {
        let mask = self
            .inner
            .is_nan()
            .map_err(|e| PolarsException::new(format!("fillNan failed: {}", e)))?;
        let value_series = zval_to_typed_scalar_series(&self.inner, value)?;
        let s = value_series
            .zip_with(&mask, &self.inner)
            .map_err(|e| PolarsException::new(format!("fillNan failed: {}", e)))?;
        Ok(Self { inner: s })
    }

    /// Fill null values using the specified value or strategy
    /// @param mixed $value Fill value (takes precedence over $strategy when not null)
    /// @param string|null $strategy One of: forward, backward, min, max, mean, zero, one
    /// @param int|null $limit Maximum number of consecutive nulls to fill (forward/backward)
    pub fn fill_null(
        &self,
        value: Option<&Zval>,
        strategy: Option<String>,
        limit: Option<i64>,
    ) -> ExtResult<Self> {
        if let Some(v) = value {
            if v.get_type() != PhpDataType::Null {
                let mask = self.inner.is_null();
                let value_series = zval_to_typed_scalar_series(&self.inner, v)?;
                let s = value_series
                    .zip_with(&mask, &self.inner)
                    .map_err(|e| PolarsException::new(format!("fillNull failed: {}", e)))?;
                return Ok(Self { inner: s });
            }
        }
        let strategy = strategy.ok_or_else(|| {
            PolarsException::new(
                "fillNull requires either a value or a strategy (forward, backward, min, max, mean, zero, one)"
                    .to_string(),
            )
        })?;
        let limit = limit.map(|l| l.max(0) as IdxSize);
        let strat = match strategy.to_lowercase().as_str() {
            "forward" => FillNullStrategy::Forward(limit),
            "backward" => FillNullStrategy::Backward(limit),
            "min" => FillNullStrategy::Min,
            "max" => FillNullStrategy::Max,
            "mean" => FillNullStrategy::Mean,
            "zero" => FillNullStrategy::Zero,
            "one" => FillNullStrategy::One,
            _ => {
                return Err(PolarsException::new(format!(
                    "Unknown fillNull strategy: '{}'. Use: forward, backward, min, max, mean, zero, one",
                    strategy
                )));
            }
        };
        let filled = self
            .inner
            .fill_null(strat)
            .map_err(|e| PolarsException::new(format!("fillNull failed: {}", e)))?;
        Ok(Self { inner: filled })
    }

    /// Filter elements by a boolean mask
    pub fn filter(&self, predicate: &PhpSeries) -> ExtResult<Self> {
        let mask = predicate.inner.bool().map_err(|e| {
            PolarsException::new(format!("filter predicate must be a boolean Series: {}", e))
        })?;
        let s = self
            .inner
            .filter(mask)
            .map_err(|e| PolarsException::new(format!("filter failed: {}", e)))?;
        Ok(Self { inner: s })
    }

    /// Take values by index
    #[php(defaults(nullOnOob = false))]
    pub fn gather(&self, indices: &ZendHashTable, nullOnOob: bool) -> ExtResult<Self> {
        let idx = zval_array_to_vec_i64(indices)?;
        let idx: Vec<IdxSize> = idx
            .iter()
            .map(|&i| {
                if i < 0 {
                    Err(PolarsException::new(format!(
                        "gather indices must be >= 0, got {}",
                        i
                    )))
                } else {
                    Ok(i as IdxSize)
                }
            })
            .collect::<ExtResult<Vec<_>>>()?;
        if nullOnOob {
            let n = self.inner.len();
            let out: Vec<AnyValue<'static>> = idx
                .iter()
                .map(|&i| {
                    if (i as usize) < n {
                        self.inner
                            .get(i as usize)
                            .map(|av| av.into_static())
                            .unwrap_or(AnyValue::Null)
                    } else {
                        AnyValue::Null
                    }
                })
                .collect();
            let s = Series::from_any_values_and_dtype(
                self.inner.name().clone(),
                &out,
                self.inner.dtype(),
                true,
            )
            .map_err(|e| PolarsException::new(format!("gather failed: {}", e)))?;
            Ok(Self { inner: s })
        } else {
            let idx_ca = IdxCa::new_vec(PlSmallStr::EMPTY, idx);
            let s = self
                .inner
                .take(&idx_ca)
                .map_err(|e| PolarsException::new(format!("gather failed: {}", e)))?;
            Ok(Self { inner: s })
        }
    }

    /// Take every nth value in the Series, starting at offset
    #[php(name = "gatherEvery", defaults(offset = 0))]
    pub fn gather_every(&self, n: i64, offset: i64) -> ExtResult<Self> {
        if n <= 0 {
            return Err(PolarsException::new(
                "gatherEvery n must be > 0".to_string(),
            ));
        }
        let s = self
            .inner
            .gather_every(n as usize, offset.max(0) as usize)
            .map_err(|e| PolarsException::new(format!("gatherEvery failed: {}", e)))?;
        Ok(Self { inner: s })
    }

    /// Interpolate intermediate values
    #[php(defaults(method = "linear".to_string()))]
    pub fn interpolate(&self, method: String) -> ExtResult<Self> {
        let m = match method.to_lowercase().as_str() {
            "linear" => InterpolationMethod::Linear,
            "nearest" => InterpolationMethod::Nearest,
            _ => {
                return Err(PolarsException::new(format!(
                    "Unknown interpolate method: '{}'. Use: linear, nearest",
                    method
                )));
            }
        };
        Ok(Self {
            inner: interpolate_op(&self.inner, m),
        })
    }

    /// Interpolate intermediate values with x-coordinates based on another Series
    #[php(name = "interpolateBy")]
    pub fn interpolate_by(&self, by: &PhpSeries) -> ExtResult<Self> {
        let by_is_sorted = by.inner.is_sorted_flag() == IsSorted::Ascending;
        let out = interpolate_by_op(
            &Column::from(self.inner.clone()),
            &Column::from(by.inner.clone()),
            by_is_sorted,
        )
        .map_err(|e| PolarsException::new(format!("interpolateBy failed: {}", e)))?;
        Ok(Self {
            inner: out.as_materialized_series_maintain_scalar(),
        })
    }

    /// Get the first n elements (alias of head)
    #[php(defaults(n = 10))]
    pub fn limit(&self, n: i64) -> Self {
        Self {
            inner: self.inner.limit(n.max(0) as usize),
        }
    }

    /// Create a new Series of the given length filled with the value at the given index
    #[php(name = "newFromIndex")]
    pub fn new_from_index(&self, index: i64, length: i64) -> ExtResult<Self> {
        let index = index.max(0) as usize;
        let length = length.max(0) as usize;
        if !self.inner.is_empty() && index >= self.inner.len() {
            return Err(PolarsException::new(format!(
                "newFromIndex index {} out of bounds for Series with {} elements",
                index,
                self.inner.len()
            )));
        }
        Ok(Self {
            inner: self.inner.new_from_index(index, length),
        })
    }

    /// Create a single chunk of memory for this Series
    #[php(defaults(inPlace = false))]
    pub fn rechunk(&mut self, inPlace: bool) -> ExtResult<Option<Self>> {
        let rechunked = self.inner.rechunk();
        if inPlace {
            self.inner = rechunked;
            Ok(None)
        } else {
            Ok(Some(Self { inner: rechunked }))
        }
    }

    /// Repeat the elements in this Series as specified by the given integer Series
    #[php(name = "repeatBy")]
    pub fn repeat_by(&self, by: &PhpSeries) -> ExtResult<Self> {
        let by_cast = by
            .inner
            .cast(&IDX_DTYPE)
            .map_err(|e| PolarsException::new(format!("repeatBy 'by' must be integer: {}", e)))?;
        let by_idx = by_cast
            .idx()
            .map_err(|e| PolarsException::new(format!("repeatBy 'by' must be integer: {}", e)))?;
        let out = repeat_by_op(&self.inner, by_idx)
            .map_err(|e| PolarsException::new(format!("repeatBy failed: {}", e)))?;
        Ok(Self {
            inner: out.into_series(),
        })
    }

    /// Reshape this Series to a flat Series or an Array Series (-1 infers the dimension)
    pub fn reshape(&self, dimensions: &ZendHashTable) -> ExtResult<Self> {
        let mut dims: Vec<ReshapeDimension> = Vec::new();
        for (_, v) in dimensions.iter() {
            let d = v.long().ok_or_else(|| {
                PolarsException::new("reshape dimensions must be integers".into())
            })?;
            if d < 0 {
                dims.push(ReshapeDimension::Infer);
            } else {
                dims.push(ReshapeDimension::Specified(Dimension::new(d as u64)));
            }
        }
        let s = self
            .inner
            .reshape_array(&dims)
            .map_err(|e| PolarsException::new(format!("reshape failed: {}", e)))?;
        Ok(Self { inner: s })
    }

    /// Compress the Series data using run-length encoding (returns a struct Series with len/run fields)
    pub fn rle(&self) -> ExtResult<Self> {
        let col = Column::from(self.inner.clone());
        let out = rle_op(&col).map_err(|e| PolarsException::new(format!("rle failed: {}", e)))?;
        Ok(Self {
            inner: out.as_materialized_series_maintain_scalar(),
        })
    }

    /// Get a distinct integer ID for each run of identical values
    #[php(name = "rleId")]
    pub fn rle_id(&self) -> ExtResult<Self> {
        let col = Column::from(self.inner.clone());
        let out =
            rle_id_op(&col).map_err(|e| PolarsException::new(format!("rleId failed: {}", e)))?;
        Ok(Self {
            inner: out.as_materialized_series_maintain_scalar(),
        })
    }

    /// Randomly sample by count or fraction
    /// @param int|null $n Number of elements to sample (ignored if $fraction is set)
    /// @param float|null $fraction Fraction of elements to sample (0.0 to 1.0), overrides $n
    /// @param bool $withReplacement Allow sampling with replacement
    /// @param bool $shuffle Shuffle the sampled elements
    /// @param int|null $seed Random seed for reproducibility
    #[php(defaults(withReplacement = false, shuffle = false))]
    pub fn sample(
        &self,
        n: Option<i64>,
        fraction: Option<f64>,
        withReplacement: bool,
        shuffle: bool,
        seed: Option<i64>,
    ) -> ExtResult<Self> {
        let seed = seed.map(|s| s as u64);
        let inner = if let Some(frac) = fraction {
            self.inner
                .sample_frac(frac, withReplacement, Some(shuffle), seed)
                .map_err(|e| PolarsException::new(format!("sample failed: {}", e)))?
        } else {
            match n {
                Some(n) if n > 0 => self
                    .inner
                    .sample_n(n as usize, withReplacement, Some(shuffle), seed)
                    .map_err(|e| PolarsException::new(format!("sample failed: {}", e)))?,
                _ => {
                    return Err(PolarsException::new(
                        "sample requires either n (> 0) or fraction".to_string(),
                    ));
                }
            }
        };
        Ok(Self { inner })
    }

    /// Shuffle the contents of this Series
    pub fn shuffle(&self, seed: Option<i64>) -> Self {
        Self {
            inner: self.inner.shuffle(seed.map(|s| s as u64)),
        }
    }

    /// Shift values by the given number of indices (shifted-in values are null unless fillValue is given)
    #[php(defaults(n = 1))]
    pub fn shift(&self, n: i64, fillValue: Option<&Zval>) -> ExtResult<Self> {
        let shifted = self.inner.shift(n);
        if let Some(v) = fillValue {
            if v.get_type() != PhpDataType::Null {
                let value_series = zval_to_typed_scalar_series(&shifted, v)?;
                let mask = shifted.is_null();
                let out = value_series
                    .zip_with(&mask, &shifted)
                    .map_err(|e| PolarsException::new(format!("shift failed: {}", e)))?;
                return Ok(Self { inner: out });
            }
        }
        Ok(Self { inner: shifted })
    }

    /// Shrink numeric Series to the minimal required datatype
    #[php(name = "shrinkDtype")]
    pub fn shrink_dtype(&self) -> ExtResult<Self> {
        let s = self
            .inner
            .shrink_type()
            .map_err(|e| PolarsException::new(format!("shrinkDtype failed: {}", e)))?;
        Ok(Self { inner: s })
    }

    /// Shrink Series memory usage (in place)
    #[php(name = "shrinkToFit")]
    pub fn shrink_to_fit(&mut self) {
        self.inner.shrink_to_fit();
    }

    /// Execute a SQL query against the Series (registered as a single-column table)
    #[php(defaults(tableName = "self".to_string()))]
    pub fn sql(&self, query: String, tableName: String) -> ExtResult<PhpDataFrame> {
        let df = DataFrame::new_infer_height(vec![Column::from(self.inner.clone())])
            .map_err(|e| PolarsException::new(format!("sql failed: {}", e)))?;
        let mut ctx = SQLContext::new();
        ctx.register(&tableName, df.lazy());
        let lf = ctx
            .execute(&query)
            .map_err(|e| PolarsException::new(format!("sql query failed: {}", e)))?;
        let out = lf
            .collect()
            .map_err(|e| PolarsException::new(format!("sql query failed: {}", e)))?;
        Ok(PhpDataFrame::from(out))
    }

    /// Get dummy/indicator variables (returns a DataFrame)
    #[php(name = "toDummies", defaults(dropFirst = false, dropNulls = false))]
    pub fn to_dummies(
        &self,
        separator: Option<String>,
        dropFirst: bool,
        dropNulls: bool,
    ) -> ExtResult<PhpDataFrame> {
        let df = self
            .inner
            .to_dummies(separator.as_deref(), dropFirst, dropNulls)
            .map_err(|e| PolarsException::new(format!("toDummies failed: {}", e)))?;
        Ok(PhpDataFrame::from(df))
    }

    /// Take values from self or other based on the given boolean mask
    /// (where the mask is true the value from this Series is kept, otherwise from $other)
    #[php(name = "zipWith")]
    pub fn zip_with(&self, mask: &PhpSeries, other: &PhpSeries) -> ExtResult<Self> {
        let mask_ca = mask.inner.bool().map_err(|e| {
            PolarsException::new(format!("zipWith mask must be a boolean Series: {}", e))
        })?;
        let out = self
            .inner
            .zip_with(mask_ca, &other.inner)
            .map_err(|e| PolarsException::new(format!("zipWith failed: {}", e)))?;
        Ok(Self { inner: out })
    }

    /// Display the Series
    #[php(name = "__toString")]
    pub fn __to_string(&self) -> String {
        format!("{}", self.inner)
    }
}

// ==================== Helper Functions ====================

/// Convert a PHP Zval to a Series with a single value, matching the dtype of the reference series
fn zval_to_scalar_series(reference: &Series, value: &Zval) -> ExtResult<Series> {
    let len = reference.len();
    let name = reference.name();

    match value.get_type() {
        PhpDataType::Long => {
            let v = value.long().unwrap();
            Ok(Series::new(name.clone(), vec![v; len]))
        }
        PhpDataType::Double => {
            let v = value.double().unwrap();
            Ok(Series::new(name.clone(), vec![v; len]))
        }
        PhpDataType::String => {
            let v = value.string().unwrap();
            Ok(Series::new(name.clone(), vec![v; len]))
        }
        PhpDataType::Bool | PhpDataType::True | PhpDataType::False => {
            let v = value.bool().unwrap();
            Ok(Series::new(name.clone(), vec![v; len]))
        }
        PhpDataType::Null => {
            let values: Vec<Option<i64>> = vec![None; len];
            Ok(Series::new(name.clone(), values))
        }
        _ => Err(PolarsException::new(format!(
            "Unsupported type for comparison: {}",
            value.get_type()
        ))),
    }
}

/// Convert a PHP Zval to an owned Polars AnyValue
fn zval_to_any_value(value: &Zval) -> ExtResult<AnyValue<'static>> {
    match value.get_type() {
        PhpDataType::Long => Ok(AnyValue::Int64(value.long().unwrap())),
        PhpDataType::Double => Ok(AnyValue::Float64(value.double().unwrap())),
        PhpDataType::String => Ok(AnyValue::StringOwned(PlSmallStr::from(
            value.string().unwrap(),
        ))),
        PhpDataType::Bool | PhpDataType::True | PhpDataType::False => {
            Ok(AnyValue::Boolean(value.bool().unwrap()))
        }
        PhpDataType::Null => Ok(AnyValue::Null),
        _ => Err(PolarsException::new(format!(
            "Unsupported type for value: {}",
            value.get_type()
        ))),
    }
}

/// Convert a PHP array of integers to Vec<i64>
fn zval_array_to_vec_i64(arr: &ZendHashTable) -> ExtResult<Vec<i64>> {
    arr.values()
        .map(|v| {
            v.long()
                .ok_or_else(|| PolarsException::new("Expected an array of integers".to_string()))
        })
        .collect()
}

/// Convert a PHP array of numbers (int or float) to Vec<f64>
fn zval_array_to_vec_f64(arr: &ZendHashTable) -> ExtResult<Vec<f64>> {
    arr.values()
        .map(|v| match v.get_type() {
            PhpDataType::Long => Ok(v.long().unwrap() as f64),
            PhpDataType::Double => Ok(v.double().unwrap()),
            _ => Err(PolarsException::new(
                "Expected an array of numbers".to_string(),
            )),
        })
        .collect()
}

/// Convert a PHP array of \\Polars\\Series objects to Vec<Series>
fn zval_array_to_series_list(arr: &ZendHashTable) -> ExtResult<Vec<Series>> {
    arr.values()
        .map(|v| {
            v.extract::<&PhpSeries>()
                .map(|s| s.inner.clone())
                .ok_or_else(|| {
                    PolarsException::new(
                        "Expected an array of \\Polars\\Series objects".to_string(),
                    )
                })
        })
        .collect()
}

/// Convert a PHP Zval to a Series filled with the value, cast to the reference dtype
fn zval_to_typed_scalar_series(reference: &Series, value: &Zval) -> ExtResult<Series> {
    let s = zval_to_scalar_series(reference, value)?;
    s.cast(reference.dtype())
        .map_err(|e| PolarsException::new(format!("Cannot cast fill value to Series dtype: {}", e)))
}

/// Convert a PHP Zval (a \\Polars\\Series or an array of values) to a Series
fn zval_to_series_arg(value: &Zval) -> ExtResult<Series> {
    if let Some(s) = value.extract::<&PhpSeries>() {
        return Ok(s.inner.clone());
    }
    if let Some(arr) = value.array() {
        let vals: Vec<Zval> = arr.values().map(|v: &Zval| v.shallow_clone()).collect();
        return zval_vec_to_series("other", vals);
    }
    Err(PolarsException::new(format!(
        "Expected a \\Polars\\Series or an array, got {}",
        value.get_type()
    )))
}

/// Convert a numeric Polars AnyValue to f64
fn any_value_to_f64(av: &AnyValue) -> Option<f64> {
    match av {
        AnyValue::Float64(v) => Some(*v),
        AnyValue::Float32(v) => Some(*v as f64),
        AnyValue::Int64(v) => Some(*v as f64),
        AnyValue::Int32(v) => Some(*v as f64),
        AnyValue::Int16(v) => Some(*v as f64),
        AnyValue::Int8(v) => Some(*v as f64),
        AnyValue::UInt64(v) => Some(*v as f64),
        AnyValue::UInt32(v) => Some(*v as f64),
        AnyValue::UInt16(v) => Some(*v as f64),
        AnyValue::UInt8(v) => Some(*v as f64),
        _ => None,
    }
}

/// Render a Polars AnyValue as a plain string (for describe() on non-numeric Series)
fn any_value_to_display(av: &AnyValue) -> String {
    match av {
        AnyValue::Null => "null".to_string(),
        AnyValue::Boolean(v) => v.to_string(),
        AnyValue::String(v) => v.to_string(),
        AnyValue::StringOwned(v) => v.to_string(),
        AnyValue::Binary(v) => String::from_utf8_lossy(v).to_string(),
        AnyValue::BinaryOwned(v) => String::from_utf8_lossy(v).to_string(),
        other => format!("{:?}", other),
    }
}

// ==================== Trait Implementations ====================

impl From<Series> for PhpSeries {
    fn from(series: Series) -> Self {
        PhpSeries { inner: series }
    }
}

impl From<PhpSeries> for Series {
    fn from(php_series: PhpSeries) -> Self {
        php_series.inner
    }
}
