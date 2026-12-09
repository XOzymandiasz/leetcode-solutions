pub struct Solution;

impl Solution {
    pub fn search_insert(nums: Vec<i32>, target: i32) -> i32 {
        let mut index = 0;
        let mut jump = nums.len().next_power_of_two();

        while jump > 0 {
            let next_index = index + jump;
            if next_index <= nums.len() && nums[next_index - 1] < target {
                index = next_index;
            }
            jump /= 2;
        }

        index as i32
    }
}
