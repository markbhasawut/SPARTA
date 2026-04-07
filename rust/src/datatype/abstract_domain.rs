/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

//! Defines the core `AbstractDomain` trait for abstract interpretation.
//!
//! An abstract domain represents a set of possible values or states in a program.
//! It forms a lattice with a partial order (`leq`), the least element (`bottom`),
//! and the greatest element (`top`). It provides operations for merging states (`join`, `widen`)
//! and intersecting states (`meet`, `narrow`).

/// The fundamental trait for elements of an abstract domain in abstract interpretation.
///
/// An abstract domain must form a lattice or a semi-lattice. The elements represent
/// sets of concrete values or program states.
pub trait AbstractDomain: Clone + Eq {
    /// Returns the least element of the abstract domain, commonly denoted as `⊥` (bottom).
    ///
    /// This element represents the empty set of concrete states, typically unreachable code.
    fn bottom() -> Self;

    /// Returns the greatest element of the abstract domain, commonly denoted as `⊤` (top).
    ///
    /// This element represents all possible concrete states, providing no specific information.
    fn top() -> Self;

    /// Returns `true` if this element is the bottom element (`⊥`).
    fn is_bottom(&self) -> bool;

    /// Returns `true` if this element is the top element (`⊤`).
    fn is_top(&self) -> bool;

    /// Checks if this element is less than or equal to another element in the lattice.
    ///
    /// Mathematically, returns `true` if `self ⊑ rhs`. This means that the set of states
    /// represented by `self` is a subset of or equal to the states represented by `rhs`.
    fn leq(&self, rhs: &Self) -> bool;

    /// Computes the join (the least upper bound or supremum) of `self` and `rhs`.
    ///
    /// The join operation, denoted as `self ⊔ rhs`, merges the information from both elements.
    /// It returns an element that over-approximates the union of the states represented by `self` and `rhs`.
    fn join(mut self, rhs: Self) -> Self {
        self.join_with(rhs);
        self
    }

    /// Computes the meet (the greatest lower bound or infimum) of `self` and `rhs`.
    ///
    /// The meet operation, denoted as `self ⊓ rhs`, intersects the information from both elements.
    /// It returns an element that over-approximates the intersection of the states represented by `self` and `rhs`.
    fn meet(mut self, rhs: Self) -> Self {
        self.meet_with(rhs);
        self
    }

    /// Computes the widening of `self` and `rhs`.
    ///
    /// Widening, denoted as `self ∇ rhs`, is used to guarantee termination of fixed-point
    /// computations in abstract domains with infinite ascending chains. It extrapolates
    /// the sequence of elements to a limit.
    fn widen(mut self, rhs: Self) -> Self {
        self.widen_with(rhs);
        self
    }

    /// Computes the narrowing of `self` and `rhs`.
    ///
    /// Narrowing, denoted as `self ∆ rhs`, is used to improve the precision of an
    /// over-approximated fixed point obtained via widening. It guarantees termination in domains
    /// with infinite descending chains.
    fn narrow(mut self, rhs: Self) -> Self {
        self.narrow_with(rhs);
        self
    }

    /// Mutates `self` to be the join of `self` and `rhs`.
    fn join_with(&mut self, rhs: Self);

    /// Mutates `self` to be the meet of `self` and `rhs`.
    fn meet_with(&mut self, rhs: Self);

    /// Mutates `self` to be the widening of `self` and `rhs`.
    fn widen_with(&mut self, rhs: Self);

    /// Mutates `self` to be the narrowing of `self` and `rhs`.
    fn narrow_with(&mut self, rhs: Self);
}
