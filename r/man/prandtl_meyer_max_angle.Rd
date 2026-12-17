% Made by r/tools/generate.py. Do not edit.
\name{prandtl_meyer_max_angle}
\alias{prandtl_meyer_max_angle}
\alias{prandtl_meyer_max_angle_f32}
\title{prandtl meyer max angle}
\description{Tells you the largest angle that an expansion can turn a flow from Mach 1, for the gas that you give.}
\usage{
prandtl_meyer_max_angle(gamma)
prandtl_meyer_max_angle_f32(gamma)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
}
\value{The limit angle (radian).}
