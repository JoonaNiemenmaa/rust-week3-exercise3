use crate::game::Country::Country;

pub struct Player<'a> {
    country: &'a Country,
}

impl<'a> Player<'a> {
    pub fn new(country: &'a Country) -> Self {
        Player { country: country }
    }

    pub fn get_country(&self) -> &Country {
        &self.country
    }

    pub fn inspect(&self) {
        println!("An inspection has been completed..");
        println!("Country information:");
        self.country.print();
    }
}
