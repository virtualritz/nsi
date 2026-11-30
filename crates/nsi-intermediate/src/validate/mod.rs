//! Read-only validation of a recorded [`Scene`].
//!
//! `nsi-intermediate` records what a producer wrote and resolves the
//! facts a backend needs. It deliberately knows no product vocabulary:
//! which node types exist, which attributes a node must carry and which
//! streams a connection may join belong to the consumer. So the checks
//! split in two:
//!
//! - [`Scene::validate_links`] proves the structure every ɴsɪ scene
//!   shares -- every edge endpoint is a node the scene holds, and no
//!   connection loop exists.
//! - [`Scene::validate`] adds the checks a [`SceneSchema`] makes
//!   possible: required connections and stream compatibility.
//!
//! Nothing here mutates the scene, renders, or touches the filesystem.
//!
//! # Order
//!
//! Errors are deterministic. Link errors come first, in edge insertion
//! order; then cycles, in depth-first discovery order; then missing
//! connections, in node insertion order and then schema order; then
//! stream mismatches, in edge insertion order. A cycle's handles start
//! at the earliest handle the scene holds, with `.root` and `.global`
//! ranked after every created node.
//!
//! # No recursion
//!
//! The cycle search is an iterative depth-first search over an explicit
//! stack, so a scene of thousands of chained nodes cannot overflow the
//! caller's stack.
//!
//! # `None` means the schema does not say
//!
//! Every [`SceneSchema`] question answers `Option`. `None` is never a
//! scene error: it means the schema has no opinion, so the comparison
//! is skipped. A required attribute whose default is `None` is a defect
//! of the schema, proven by the schema's own tests, not something this
//! validator reports.

use core::fmt;

use crate::{
    GLOBAL, HashMap, HashSet, OwnedArgument, ROOT, Scene,
    edge::{Edge, EdgeKind},
};

/// One requirement of a node type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Required<'a> {
    /// The attribute or connection name.
    pub name: &'a str,
    /// True for a connection attribute.
    pub connection: bool,
}

/// What the validator needs to know about a product's node types.
///
/// Every method has a default, so an empty implementation accepts any
/// structurally valid scene. Implementations answer for their own
/// vocabulary; the validator never invents one.
///
/// The trait is object safe, and a `&dyn SceneSchema` is itself a
/// [`SceneSchema`], so a caller that erased the type can still pass it
/// to [`Scene::validate`].
pub trait SceneSchema {
    /// The canonical node type name, or `None` when the type is unknown.
    ///
    /// Implementations may accept draft spellings here. The default
    /// treats every type as unknown.
    fn node_type(&self, _name: &str) -> Option<&str> {
        None
    }

    /// The attributes and connections that a node of `node_type` must
    /// have at a flush.
    ///
    /// The default is empty.
    fn required(&self, _node_type: &str) -> &[Required<'_>] {
        &[]
    }

    /// The stream name an input attribute accepts, or `None` for an
    /// attribute that carries a value rather than a connection.
    ///
    /// The default is `None`.
    fn input_stream(&self, _node_type: &str, _attribute: &str) -> Option<&str> {
        None
    }

    /// The stream name an output of `node_type` carries. `from_attribute`
    /// is the output port, or `None` for the node itself.
    ///
    /// The default is `None`.
    fn output_stream(
        &self,
        _node_type: &str,
        _from_attribute: Option<&str>,
    ) -> Option<&str> {
        None
    }

    /// The default of a known attribute.
    ///
    /// `Some` means the schema knows the attribute and returns its
    /// default. `None` means the schema does not know the attribute;
    /// there is no known attribute without a default, because every
    /// known attribute changes some renderer behaviour and that
    /// behaviour has a default. A schema that lists an attribute as
    /// required but answers `None` here is its own defect; the schema
    /// tests assert that every required attribute has a default. The
    /// scene validator does not turn it into a scene error.
    ///
    /// The default is `None`.
    fn default_value(
        &self,
        _node_type: &str,
        _attribute: &str,
    ) -> Option<OwnedArgument> {
        None
    }
}

impl<T: SceneSchema + ?Sized> SceneSchema for &T {
    fn node_type(&self, name: &str) -> Option<&str> {
        <T as SceneSchema>::node_type(*self, name)
    }

    fn required(&self, node_type: &str) -> &[Required<'_>] {
        <T as SceneSchema>::required(*self, node_type)
    }

    fn input_stream(&self, node_type: &str, attribute: &str) -> Option<&str> {
        <T as SceneSchema>::input_stream(*self, node_type, attribute)
    }

    fn output_stream(
        &self,
        node_type: &str,
        from_attribute: Option<&str>,
    ) -> Option<&str> {
        <T as SceneSchema>::output_stream(*self, node_type, from_attribute)
    }

    fn default_value(
        &self,
        node_type: &str,
        attribute: &str,
    ) -> Option<OwnedArgument> {
        <T as SceneSchema>::default_value(*self, node_type, attribute)
    }
}

/// One reason a scene cannot be flushed.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ValidationError {
    /// An edge names a handle that the scene does not hold.
    UnresolvedHandle {
        /// The source handle the edge names.
        from: String,
        /// The output port the edge reads, if it names one.
        from_attribute: Option<String>,
        /// The destination handle the edge names.
        to: String,
        /// The destination attribute the edge writes.
        to_attribute: String,
    },
    /// A connection loop. The handles are listed once, in visit order.
    Cycle {
        /// The handles in the loop, starting at the earliest in the
        /// scene.
        handles: Vec<String>,
    },
    /// A required connection is absent. Attributes are never this error:
    /// ɴsɪ gives a required attribute a default, so it is present.
    MissingConnection {
        /// The node missing its connection.
        handle: String,
        /// The absent connection's destination attribute.
        attribute: String,
    },
    /// A connection joins two different stream names.
    WrongStream {
        /// The destination node of the connection.
        handle: String,
        /// The destination attribute of the connection.
        attribute: String,
        /// The stream the input accepts.
        expected: String,
        /// The stream the output carries.
        found: String,
    },
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnresolvedHandle {
                from,
                from_attribute,
                to,
                to_attribute,
            } => match from_attribute {
                Some(port) => write!(
                    f,
                    "ɴsɪ connection from node {from:?} port {port:?} to \
                     node {to:?} attribute {to_attribute:?} names a node \
                     the scene does not hold"
                ),
                None => write!(
                    f,
                    "ɴsɪ connection from node {from:?} to node {to:?} \
                     attribute {to_attribute:?} names a node the scene \
                     does not hold"
                ),
            },
            Self::Cycle { handles } => {
                f.write_str("ɴsɪ connection cycle: ")?;
                for (index, handle) in handles.iter().enumerate() {
                    if index > 0 {
                        f.write_str(" -> ")?;
                    }
                    write!(f, "{handle:?}")?;
                }
                Ok(())
            }
            Self::MissingConnection { handle, attribute } => write!(
                f,
                "ɴsɪ node {handle:?} is missing its required connection \
                 {attribute:?}"
            ),
            Self::WrongStream {
                handle,
                attribute,
                expected,
                found,
            } => write!(
                f,
                "ɴsɪ connection into node {handle:?} attribute \
                 {attribute:?} expects stream {expected:?}, found \
                 {found:?}"
            ),
        }
    }
}

impl core::error::Error for ValidationError {}

/// The output port an edge reads, or `None` for the node itself.
///
/// Only a shader-network edge names a source port; [`classify_on`]
/// stores it in the kind, so this is the edge's `from_attribute`
/// without a second copy in [`Edge`].
///
/// [`classify_on`]: crate::classify_on
fn from_attribute(edge: &Edge) -> Option<&str> {
    match &edge.kind {
        EdgeKind::ShaderNetwork { from_port, .. } => Some(from_port.as_str()),
        _ => None,
    }
}

impl Scene {
    /// Structural validation that needs no schema.
    ///
    /// Every edge endpoint, `from` and `to`, must be a node the scene
    /// holds. `.root` and `.global` count: ɴsɪ reserves them and they
    /// need no `create`.
    ///
    /// Linear in nodes plus edges. It allocates the error vector and
    /// nothing else.
    ///
    /// # Errors
    ///
    /// A non-empty vector of errors, in a deterministic order: edge
    /// insertion order.
    pub fn validate_links(&self) -> Result<(), Vec<ValidationError>> {
        let errors = self.link_errors();
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    /// Validate the scene against a product's [`SceneSchema`].
    ///
    /// The checks, in order: unresolved handles, connection cycles,
    /// missing required connections, and stream mismatches. A cycle is
    /// reported once, with its handles starting at the earliest handle
    /// the scene holds. The search is iterative, so the scene's depth
    /// does not bound the caller's stack.
    ///
    /// A required **attribute** never fails: ɴsɪ gives every attribute
    /// a default, and [`SceneSchema::default_value`] confirms the
    /// schema knows it. Only a required **connection** can produce
    /// [`ValidationError::MissingConnection`].
    ///
    /// `None` from the schema -- an unknown node type, an unknown
    /// stream -- skips the corresponding check. It is not an error.
    ///
    /// # Errors
    ///
    /// A non-empty vector of errors, in a deterministic order: links,
    /// then cycles, then missing connections, then stream mismatches.
    pub fn validate<P: SceneSchema>(
        &self,
        schema: &P,
    ) -> Result<(), Vec<ValidationError>> {
        let schema: &dyn SceneSchema = schema;
        let mut errors = self.link_errors();
        errors.extend(self.cycle_errors());
        errors.extend(self.missing_connections(schema));
        errors.extend(self.stream_errors(schema));
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    /// Every edge with an endpoint the scene does not hold.
    fn link_errors(&self) -> Vec<ValidationError> {
        self.edges()
            .filter(|edge| {
                !self.is_known(edge.from()) || !self.is_known(edge.to())
            })
            .map(|edge| ValidationError::UnresolvedHandle {
                from: edge.from().to_string(),
                from_attribute: from_attribute(edge).map(str::to_string),
                to: edge.to().to_string(),
                to_attribute: edge.kind.to_attribute().to_string(),
            })
            .collect()
    }

    /// Every connection loop, once, rotated to the earliest handle.
    fn cycle_errors(&self) -> Vec<ValidationError> {
        let order = self
            .nodes()
            .map(|(handle, _)| handle)
            .chain([ROOT, GLOBAL])
            .collect::<Vec<_>>();
        let rank: HashMap<&str, usize> = order
            .iter()
            .enumerate()
            .map(|(position, &handle)| (handle, position))
            .collect();

        let mut adjacency: Vec<Vec<usize>> = vec![Vec::new(); order.len()];
        for edge in self.edges().filter(|edge| {
            self.is_known(edge.from()) && self.is_known(edge.to())
        }) {
            // Indices exist for every known handle: `order` holds the
            // nodes and the two reserved handles `is_known` accepts.
            // SAFETY: `is_known` accepted both endpoints, so `rank`
            // holds them.
            let from = *rank.get(edge.from()).expect("known handle");
            let to = *rank.get(edge.to()).expect("known handle");
            adjacency[from].push(to);
        }

        let mut state = vec![0u8; order.len()];
        let mut stack: Vec<(usize, usize)> = Vec::new();
        let mut path: Vec<usize> = Vec::new();
        let mut seen: HashSet<Vec<String>> = HashSet::default();
        let mut errors = Vec::new();

        for start in 0..order.len() {
            if state[start] != 0 {
                continue;
            }
            state[start] = 1;
            stack.push((start, 0));
            path.push(start);

            while let Some(frame) = stack.last_mut() {
                let node = frame.0;
                let next = frame.1;
                if next < adjacency[node].len() {
                    frame.1 += 1;
                    let target = adjacency[node][next];
                    match state[target] {
                        0 => {
                            state[target] = 1;
                            stack.push((target, 0));
                            path.push(target);
                        }
                        // A back edge closes a loop: the suffix of the
                        // path from `target` to the current node.
                        1 => {
                            // SAFETY: `target` is on the current path,
                            // which a grey node always is.
                            let at = path
                                .iter()
                                .position(|&index| index == target)
                                .expect("grey node on path");
                            let mut handles = path[at..]
                                .iter()
                                .map(|&index| order[index].to_string())
                                .collect::<Vec<_>>();
                            // SAFETY: the rotation offset indexes a
                            // non-empty cycle; the DFS reached itself.
                            let earliest = handles
                                .iter()
                                .enumerate()
                                .min_by_key(|(_, handle)| rank[handle.as_str()])
                                .map(|(position, _)| position)
                                .expect("non-empty cycle");
                            handles.rotate_left(earliest);
                            if seen.insert(handles.clone()) {
                                errors.push(ValidationError::Cycle { handles });
                            }
                        }
                        _ => {}
                    }
                } else {
                    state[node] = 2;
                    stack.pop();
                    path.pop();
                }
            }
        }

        errors
    }

    /// Every required connection with no edge into the node.
    fn missing_connections(
        &self,
        schema: &dyn SceneSchema,
    ) -> Vec<ValidationError> {
        let mut errors = Vec::new();
        for (handle, node) in self.nodes() {
            if let Some(node_type) = schema.node_type(node.node_type()) {
                errors.extend(
                    schema
                        .required(node_type)
                        .iter()
                        .filter(|required| required.connection)
                        .filter(|required| {
                            self.edges_to_attribute(handle, required.name)
                                .next()
                                .is_none()
                        })
                        .map(|required| ValidationError::MissingConnection {
                            handle: handle.to_string(),
                            attribute: required.name.to_string(),
                        }),
                );
            }
        }
        errors
    }

    /// Every edge whose streams disagree.
    fn stream_errors(&self, schema: &dyn SceneSchema) -> Vec<ValidationError> {
        let mut errors = Vec::new();
        for edge in self.edges() {
            let attribute = edge.kind.to_attribute();
            // A reserved handle has no node type, so the schema has
            // nothing to match against.
            if let (Some(from_node), Some(to_node)) =
                (self.node(edge.from()), self.node(edge.to()))
                && let (Some(from_type), Some(to_type)) = (
                    schema.node_type(from_node.node_type()),
                    schema.node_type(to_node.node_type()),
                )
                && let (Some(expected), Some(found)) = (
                    schema.input_stream(to_type, attribute),
                    schema.output_stream(from_type, from_attribute(edge)),
                )
                && expected != found
            {
                errors.push(ValidationError::WrongStream {
                    handle: edge.to().to_string(),
                    attribute: attribute.to_string(),
                    expected: expected.to_string(),
                    found: found.to_string(),
                });
            }
        }
        errors
    }
}

#[cfg(test)]
mod tests;
