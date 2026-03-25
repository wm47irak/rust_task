// Text Capacity Module
// 
// This module provides unlimited text capacity support for the Daily Motivation application.
// It enables handling millions to billions of characters per card without performance degradation
// on low-end hardware through virtualized rendering, efficient data structures, and memory management.

pub mod rope;
pub mod format;
pub mod virtualization;
pub mod memory;
pub mod persistence;
pub mod scroll;
