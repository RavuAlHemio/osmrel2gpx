mod model;


use std::collections::HashMap;
use std::fs::File;
use std::path::PathBuf;

use clap::Parser;
use ordered_float::NotNan;
use oxml::{Document, SerialiseOptions};

use crate::model::{Element, ElementType, OsmResponse};


const GPX_NS: &'static str = "http://www.topografix.com/GPX/1/1";


#[derive(Parser)]
struct Opts {
    #[arg(short, long)]
    pub local_file: Option<PathBuf>,

    pub relation_id: i64,
    pub gpx_output: PathBuf,
}


#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Coordinate2 {
    pub latitude: NotNan<f64>,
    pub longitude: NotNan<f64>,
}


async fn run() {
    let opts = Opts::parse();

    let osm_bs = if let Some(local_file) = opts.local_file {
        // take from local file
        std::fs::read(&local_file)
            .expect("failed to read file")
    } else {
        // fetch from OSM
        let client = reqwest::ClientBuilder::new()
            .user_agent("osmrel2gpx (github.com/RavuAlHemio/osmrel2gpx)")
            .build().expect("failed to build reqwest client");
        let response = client
            .get(format!("https://api.openstreetmap.org/api/0.6/relation/{}/full.json", opts.relation_id))
            .send().await.expect("failed to request relation from OSM API")
            .error_for_status().expect("OSM API returned error");
        let response_bytes = response
            .bytes().await.expect("failed to read OSM API response bytes");
        response_bytes.to_vec()
    };

    let top_relation_id = opts.relation_id;
    let response: OsmResponse = serde_json::from_slice(&osm_bs)
        .expect("failed to parse OSM response");

    // pick apart elements
    let mut id_to_node = HashMap::new();
    let mut id_to_way = HashMap::new();
    let mut id_to_relation = HashMap::new();
    for element in &response.elements {
        match element {
            Element::Node(n) => {
                id_to_node.insert(n.properties.id, n);
            },
            Element::Way(w) => {
                id_to_way.insert(w.properties.id, w);
            },
            Element::Relation(r) => {
                id_to_relation.insert(r.properties.id, r);
            },
        }
    }

    // find the top relation
    let top_relation = id_to_relation.get(&top_relation_id)
        .expect("OSM returned something but not the top relation");
    // pick out its ways and collect the nodes
    let mut path_node_ids = Vec::new();
    for member in &top_relation.members {
        if member.member_type == ElementType::Way {
            let member_way = id_to_way.get(&member.member_id)
                .expect("member way not found");
            let mut way_node_ids = member_way.nodes.clone();
            if way_node_ids.len() == 0 {
                continue;
            }
            if let Some(last_node_id) = path_node_ids.last() {
                // check how the new way attaches to the existing way
                if *last_node_id == way_node_ids[0] {
                    // existing end matches new start
                    path_node_ids.append(&mut way_node_ids);
                } else if last_node_id == way_node_ids.last().unwrap() {
                    // existing end matches new end
                    // => reverse the new path first
                    way_node_ids.reverse();
                    path_node_ids.append(&mut way_node_ids);
                } else {
                    // discontinuity
                    // => just append it blindly
                    // FIXME: use some distance heuristic instead?
                    path_node_ids.append(&mut way_node_ids);
                }
            } else {
                // the first segment we just toss in
                path_node_ids.append(&mut way_node_ids);
            }
        }
    }

    // pick out the coordinates
    let mut coord_pairs = Vec::with_capacity(path_node_ids.len());
    for node_id in &path_node_ids {
        let node = id_to_node.get(node_id)
            .expect("node of way not found?!");
        coord_pairs.push(Coordinate2 {
            latitude: node.lat,
            longitude: node.lon,
        });
    }

    // turn it into a GPX document
    let mut doc = Document::empty();
    let root_node = doc.root();
    let root_elem = doc.append_element(
        root_node,
        Some(GPX_NS),
        "gpx",
    )
        .expect("failed to create root element");
    doc.declare_namespace(root_elem, None, GPX_NS)
        .expect("failed to declare default namespace");
    doc.set_attribute(root_elem, None, "version", "1.1")
        .expect("failed to set root element version attribute");
    doc.set_attribute(root_elem, None, "creator", "osmrel2gpx")
        .expect("failed to set root element version attribute");

    let track = doc.append_element(
        root_elem,
        Some(GPX_NS),
        "trk",
    )
        .expect("failed to create trk element");

    let track_segment = doc.append_element(
        track,
        Some(GPX_NS),
        "trkseg",
    )
        .expect("failed to create trkseg element");

    for coord_pair in &coord_pairs {
        let point = doc.append_element(
            track_segment,
            Some(GPX_NS), 
            "trkpt",
        )
            .expect("failed to create trkpt element");
        doc.set_attribute(
            point,
            None,
            "lat",
            &format!("{}", coord_pair.latitude),
        )
            .expect("failed to set lat attribute");
        doc.set_attribute(
            point,
            None,
            "lon",
            &format!("{}", coord_pair.longitude),
        )
            .expect("failed to set lon attribute");
    }

    let mut output_file = File::create(&opts.gpx_output)
        .expect("failed to create output file");
    doc.write_xml_to(&mut output_file, &SerialiseOptions::default())
        .expect("failed to write XML");
}

#[tokio::main]
async fn main() {
    run().await
}
