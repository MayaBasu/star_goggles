
use std::fs::File;
use std::io::{BufRead, Cursor};
use fitsrs::{Fits, ImageData, Pixels, HDU, hdu::header::Xtension, DataValue, TableRowData};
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

                /*
                /*let data: Vec<_> = hdu_list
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
            let num_rows = hdu.get_header()
                .get_xtension()
                .get_num_rows();
            let rows: Vec<_> = hdu_list
                .get_data(&hdu)
                .row_iter()
                .collect();

            assert_eq!(num_rows, rows.len());
                 */

                match header_value.as_str(){
                    "SOURCES" => {
                        found_sources = true;
                        verbosity.differ("Found SOURCES binary table","");
                        let mut data: Vec<_> = hdu_list
                            .get_data(&hdu)
                            .table_data()
                            .select_fields(&[
                                ColumnId::Name("ra"),
                                ColumnId::Name("dec"),
                                ColumnId::Name("scale"),
                                ColumnId::Name("ref"),
                            ]).collect();
                        println!("{:?}", hdu_list.get_data(&hdu).table_data().cols_idx);
                        let num_rows = hdu.get_header()
                            .get_xtension()
                            .get_num_rows();

                        assert_eq!(num_rows, data.len()/4,
                                   "HDU header claims {:?} rows, only got {:?} entries for 4 columns, {:?}/3 = {:?}",
                        num_rows, data.len(), data.len(), data.len()/4);
                        verbosity.both(&format!("Parsed {:?} rows", num_rows));


                        //TODO: should I add in this checking? or trust the select fields function


                        let mut ra = Vec::new();
                        let mut dec = Vec::new();
                        let mut scale = Vec::new();
                        let mut references = Vec::new();

                        for row in 0..num_rows{
                            ra.push(get_data(&data[row*4]));
                            dec.push(get_data(&data[row*4 + 1]));
                            scale.push(get_data(&data[row*4 + 3]));
                            references.push(get_data(&data[row*4 + 2]));
                            //TODO: Oh man this is terrible, must fix this
                            //can I match on column id as a name directly?


                        }










                        //println!("row: {:?}", ra[0]);
                        //println!("references: {:?}", scale);



























                        //split the ref column by line instead of

                    }
                    "SPECTRA" => {found_spectra = true;verbosity.differ("Found SPECTRA binary table","")}
                    "WAVE" => {
                        /*
                        println!("{:?}", hdu_list.get_data(&hdu).table_data().select_fields(&[
                                ColumnId::Name("wave"),

                            ]).collect::<Vec<DataValue>>());

                         */


                        found_wave = true;verbosity.differ("Found WAVE binary table","")}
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

pub fn get_column(data:&DataValue)->usize{
    match data{

        DataValue::Double {value, column, idx} => { match column {
            ColumnId::Index(i) => {*i}
            ColumnId::Name(_) => {panic!()}
        } }
        _ => {panic!()}
    }
}

pub fn get_data(data:&DataValue)->f64{
    match data{
        DataValue::Integer {value, column, idx} =>{*value as f64}

        DataValue::Double {value, column, idx} => { *value}
        _ => {panic!()}
    }
}