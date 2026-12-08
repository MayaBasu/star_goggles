
use std::fs::File;
use std::io::{BufRead, Cursor};
use fitsrs::{Fits, ImageData, Pixels, HDU, hdu::header::Xtension, DataValue};
use fitsrs::wcs::{ImgXY, LonLat};

use std::io::{BufReader, Read};
use fitsrs::card::Value;
use fitsrs::DataValue::*;
use fitsrs::hdu::data::bintable::ColumnId;
use serde::Deserializer;
use crate::uvex::io::Verbosity;

pub fn catalog_reader(path:&str, verbosity: Verbosity){
    /*
    FITS binary table reader, designed for Hien's input cataloge format

     */
    //open fits file
    verbosity.both(&format!("Reading input catalog {:?}",path));
    let f = File::open(path).unwrap();
    let reader = BufReader::new(f);
    let mut hdu_list = Fits::from_reader(reader);

    //we expect to find three binary tables
    let mut found_sources:bool = false;
    let col_names = ["ra","dec","ref","scale"];
    let mut found_spectra:bool = false;
    let mut found_wave: bool = false;

    //let mut scale = Vec::new();


    //iterate through all the HDUs
    while let Some(Ok(hdu)) = hdu_list.next() {
        match hdu {
            HDU::Primary(_) => (), //skip primary
            //parse bin table
            HDU::XBinaryTable(hdu) => {
                //try to get EXTNAME card value
                let header_value = match hdu.get_header().get("EXTNAME")
                    .expect("Could not find EXTNAME for extension"){
                    Value::Integer { value,comment } => {panic!("Tried to parse EXTNAME as string, found {:?}",value)}
                    Value::Float { value,comment } => {panic!("Tried to parse EXTNAME as string, found {:?}",value)}
                    Value::Logical { value,comment } => {panic!("Tried to parse EXTNAME as string, found {:?}",value)}
                    Value::String { value,comment } => {value}
                    Value::Undefined => {panic!("Tried to parse EXTNAME as string, undefined")}
                    Value::Invalid(_) => {panic!("Tried to parse EXTNAME as string, found invalid")}
                };
                println!("EXTNAME: {:?}", header_value);

                match header_value.as_str(){
                    "SOURCES" => {
                        found_sources = true;
                        verbosity.differ("Found SOURCES binary table","");
                        let ra:Vec<_> = hdu_list
                            .get_data(&hdu)
                            .table_data()
                            .select_fields(&[
                                ColumnId::Name("ra"),
                                ColumnId::Name("dec"),
                                ColumnId::Name("ref"),

                            ]).collect();




                        println!("{:?}", ra.len()/3);





















                        //split the ref column by line instead of

                    }
                    "SPECTRA" => {found_spectra = true;verbosity.differ("Found SPECTRA binary table","")}
                    "WAVE" => {found_wave = true;verbosity.differ("Found WAVE binary table","")}
                    _ => {panic!("Unexpected EXTNAME value, expected are SOURCES, SPECTRA, WAVE")}
                }

                /*
                let data: Vec<_> = hdu_list

                    .get_data(&hdu)
                    .table_data()
                    // Select specific fields with the select_fields method
                    .select_fields(&[
                        ColumnId::Name("mag"),
                        ColumnId::Name("phot_bp_mean_mag"),
                        ColumnId::Name("phot_rp_mean_mag"),
                    ])
                    .collect();

                 */




                //println!("{:?}",rows[0]);


            },
            //We do not expect any other type of HDU in the input catalog
            _ => panic!("Unexpected HDU type in input catalog, only expected primary + binary extensions")
        }

    }
    assert!(found_spectra,"FITS did not contain extension with EXTNAME = SPECTRA as expected");
    assert!(found_sources,"FITS did not contain extension with EXTNAME = SOURCES as expected");
    assert!(found_wave,"FITS did not contain extension with EXTNAME = WAVE as expected");

}