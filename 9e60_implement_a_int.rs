//! Implement a interactive chatbot dashboard

/**
 * This project aims to create a interactive chatbot dashboard using Rust programming language.
 * The chatbot will be able to understand and respond to user inputs.
 *
 * The dashboard will have the following features:
 *  - User input field to accept user queries
 *  - A display area to show chatbot responses
 *  - A button to submit user input
 *
 * The chatbot will use a simple natural language processing (NLP) algorithm to understand user inputs and respond accordingly.
 */

// Importing necessary libraries
extern crate rocket;
extern crate rocket_contrib;
extern crate serde;
extern crate serde_json;

use rocket::response::content;
use rocket_contrib::templates::Template;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// Defining a struct to hold chatbot responses
#[derive(Serialize, Deserialize)]
struct Response {
    message: String,
}

// Defining a struct to hold user inputs
#[derive(Serialize, Deserialize)]
struct Input {
    query: String,
}

// Defining a struct to hold chatbot's knowledge base
struct KnowledgeBase {
    responses: HashMap<String, String>,
}

impl KnowledgeBase {
    fn new() -> Self {
        Self {
            responses: HashMap::new(),
        }
    }

    fn add_response(&mut self, query: &str, response: &str) {
        self.responses.insert(query.to_string(), response.to_string());
    }

    fn get_response(&self, query: &str) -> Option<&str> {
        self.responses.get(query).map(|s| s.as_str())
    }
}

// Defining a function to process user inputs and respond accordingly
fn process_input(input: Input, knowledge_base: &KnowledgeBase) -> Response {
    let query = input.query;
    let response = knowledge_base.get_response(&query);
    Response {
        message: response.unwrap_or("I didn't understand that!").to_string(),
    }
}

// Defining a Rocket route to handle user inputs
#[get("/")]
fn index() -> Template {
    Template::render("index", &())
}

#[post("/submit", data = "<input>")]
fn submit(input: Input, knowledge_base: rocket::State<KnowledgeBase>) -> content::Json<String> {
    let response = process_input(input, &knowledge_base);
    content::Json(serde_json::to_string(&response).unwrap())
}

// Defining a Rocket instance to mount routes
fn main() {
    let knowledge_base = KnowledgeBase::new();
    knowledge_base.add_response("hello", "Hello! How can I assist you?");
    knowledge_base.add_response("goodbye", "Goodbye! Have a nice day!");

    rocket::build()
        .mount(
            '/',
            routes![index, submit],
        )
        .manage(knowledge_base)
        .attach(Template::fairing())
        .launch();
}